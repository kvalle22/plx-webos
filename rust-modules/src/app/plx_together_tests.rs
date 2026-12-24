use super::*;
use crate::app::adapters::watch_party::WatchPartyAdapter;
use crate::app::watch_party_tracker::{Expect, Progress};
use crate::app::watch_party_player::Observed;
use plx_owp::matching::Candidate;
use plx_owp::party::{HostError, Reads};

/// A player that does what it is told, at once.
#[derive(Default)]
struct Player { file: Option<PlayingFile>, open: bool, pos: i64, paused: bool, did: Vec<PlayerAction> }
impl PlayerPort for Player {
    fn file(&self) -> Option<PlayingFile> { self.file.clone() }
    fn observe(&self) -> Observed {
        Observed {
            reads: Reads { position_ms: self.pos, paused: self.paused, buffering: false, duration_ms: Some(1_500_000), first_frame_shown: true, seek_accuracy_ms: 0 },
            progress: Progress { settled: true, paused: self.paused, rate_permille: None },
        }
    }
    fn run(&mut self, action: PlayerAction) -> Result<Option<Expect>, HostError> {
        self.did.push(action);
        match action { PlayerAction::Play => self.paused = false, PlayerAction::Pause => self.paused = true, PlayerAction::Seek { position_ms } => self.pos = position_ms, PlayerAction::SetRate { .. } => {} }
        Ok(None)
    }
    fn can_set_rate(&self) -> bool { true }
    fn in_player(&self) -> bool { self.open }
}

struct Rig { ours: Together, adapter: WatchPartyAdapter, player: Player }
impl Rig {
    fn new() -> Rig {
        let mut adapter = WatchPartyAdapter::fixture();
        let me = Me { name: "Kaze".into(), thumb: "https://plex.tv/k?x=1".into(), uid: "abc".into(), sid: 0 };
        Rig { ours: Together::join("123456", me, 7, 0, &mut adapter), adapter, player: Player::default() }
    }
    fn pump(&mut self, now: i64) -> Option<End> { self.ours.pump(now, &mut self.adapter, &mut self.player) }
    fn hear(&mut self, text: &str, now: i64) -> Option<End> {
        self.adapter.fixture_mut().arrive(Arrival::Net { key: (7, self.ours.conn), event: NetEvent::Text(text.to_owned()) });
        self.pump(now)
    }
    fn copy(&mut self, reference: Option<&str>, now: i64) {
        let answer = Ok(reference.map(|r| Candidate { id: r.into(), reference: r.into(), ..Candidate::default() }).into_iter().collect());
        self.adapter.fixture_mut().arrive(Arrival::Resolved { key: (7, self.ours.search), resolution: copies::Resolution { answer, via: None, unanswered: 0, parts: Vec::new() } });
        assert_eq!(self.pump(now), None);
    }
    fn play(&mut self, key: &str, pos: i64, now: i64) {
        self.player.file = Some(PlayingFile { machine: "m1".into(), rating_key: key.into(), part_id: 1 });
        (self.player.open, self.player.pos) = (true, pos);
        assert_eq!(self.pump(now), None);
    }
    fn said(&mut self, kind: &str) -> usize { self.adapter.fixture_mut().sent.iter().filter(|(_, t)| t.contains(&format!("\"type\":\"{kind}\""))).count() }
}

fn state(key: &str, pos: i64, extra: &str) -> String {
    format!(r#"{{"type":"state","ratingKey":"{key}","guid":"plex://movie/{key}","title":"Oppenheimer","pos":{pos},"playing":true{extra},"from":"Ana"}}"#)
}
fn welcome(state: &str) -> String { format!(r#"{{"type":"welcome","state":{state},"peers":[{{"name":"Ana","thumb":"","host":true}}],"host":false}}"#) }

#[test]
fn joining_opens_our_copy_where_the_room_is() {
    let mut rig = Rig::new();
    let url = rig.adapter.fixture_mut().opened[0].1.clone();
    assert!(url.ends_with("/room/123456?name=Kaze&thumb=https%3A%2F%2Fplex.tv%2Fk%3Fx%3D1&uid=abc"), "{url}");
    assert_eq!(rig.hear(&welcome(&state("42", 60_000, "")), 1_000), None);
    assert_eq!(rig.said("caps"), 1);
    assert_eq!(rig.ours.view().code, "123 456");
    rig.copy(Some("m1:42:9"), 2_000);
    assert_eq!(rig.ours.take_following(), [FollowEffect::Open]);
    let launch = rig.ours.launch(3_000).expect("our copy");
    assert_eq!((launch.rating_key.as_str(), launch.version, launch.resume_ns), ("42", 9, Some(62_000_000_000)));
    rig.play("42", 62_000, 3_000);
    assert!(rig.ours.attached());
    assert!(!rig.ours.press(super::super::watch_party::Press::Pause, 4_000), "the app pauses, the room hears of it");
    rig.pump(4_000);
    assert_eq!(rig.said("pause"), 1);
    rig.hear(r#"{"type":"seek","pos":900000,"from":"Ana"}"#, 5_000);
    assert_eq!(rig.player.did, [PlayerAction::Seek { position_ms: 900_000 }]);
}

#[test]
fn a_code_with_nothing_behind_it_and_a_relay_that_is_away_say_so() {
    let mut rig = Rig::new();
    assert_eq!(rig.hear(r#"{"type":"welcome","state":null,"peers":[],"host":true}"#, 1_000), Some(End::Failed(Refusal::NotFound)));
    let mut away = Rig::new();
    assert_eq!(away.pump(9_999), None);
    assert_eq!(away.pump(10_000), Some(End::Failed(Refusal::Unreachable)));
    let mut refused = Rig::new();
    refused.adapter.fixture_mut().arrive(Arrival::Net { key: (7, 1), event: NetEvent::OpenFailed });
    assert_eq!(refused.pump(10), Some(End::Failed(Refusal::Unreachable)));
}

#[test]
fn in_the_hosts_lobby_we_say_we_are_ready_and_open_when_it_starts() {
    let mut rig = Rig::new();
    rig.hear(&welcome(&state("42", 0, r#","lobby":true"#)), 1_000);
    rig.copy(Some("m1:42:9"), 2_000);
    assert!(rig.ours.take_following().is_empty() && rig.said("ready") >= 2, "found, not opened");
    assert_eq!(rig.ours.view().here, Here::NoMedia, "waiting for the host");
    rig.hear(&state("42", 0, ""), 6_000);
    assert_eq!(rig.ours.take_following(), [FollowEffect::Open]);
}

#[test]
fn back_leaves_and_the_end_waits_for_the_next_title() {
    let mut rig = Rig::new();
    rig.hear(&welcome(&state("42", 60_000, "")), 1_000);
    rig.copy(Some("m1:42:9"), 1_000);
    rig.ours.take_following();
    rig.play("42", 60_000, 2_000);
    (rig.player.file, rig.player.open) = (None, true);
    assert_eq!(rig.pump(2_500), None, "a reload in the player is not leaving it");
    rig.play("42", 1_497_000, 3_000);
    (rig.player.file, rig.player.open) = (None, false);
    assert_eq!(rig.pump(4_000), None, "it played to its end");
    rig.hear(&state("42", 1_499_000, ""), 5_000);
    assert!(rig.ours.take_following().is_empty(), "the same title again is not the next one");
    rig.hear(&state("43", 0, ""), 9_000);
    rig.copy(Some("m1:43:9"), 9_500);
    assert_eq!(rig.ours.take_following(), [FollowEffect::Open]);
    rig.play("43", 10_000, 10_000);
    (rig.player.file, rig.player.open) = (None, false);
    assert_eq!(rig.pump(11_000), Some(End::Left), "Back");
}

#[test]
fn a_dropped_connection_comes_back_to_the_same_room() {
    let mut rig = Rig::new();
    rig.hear(&welcome(&state("42", 60_000, "")), 1_000);
    rig.adapter.fixture_mut().arrive(Arrival::Net { key: (7, 1), event: NetEvent::Closed(Some(1006)) });
    assert_eq!(rig.pump(2_000), None);
    assert_eq!(rig.ours.view().phase, Phase::Reconnecting);
    assert_eq!(rig.pump(4_000), None);
    assert_eq!(rig.adapter.fixture_mut().opened.len(), 2);
    rig.hear(&welcome(&state("42", 63_000, "")), 4_500);
    assert_eq!(rig.ours.view().phase, Phase::Room);
}

#[test]
fn a_title_we_do_not_have_says_so_and_stays_in_the_room() {
    let mut rig = Rig::new();
    rig.hear(&welcome(&state("42", 0, "")), 1_000);
    rig.copy(None, 2_000);
    assert_eq!(rig.ours.view().here, Here::NoCopy);
    assert!(rig.ours.launch(3_000).is_none());
}
