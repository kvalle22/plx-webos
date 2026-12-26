use super::*;
use crate::app::adapters::watch_party::WatchPartyAdapter;
use crate::app::watch_party_tracker::{Expect, Progress};
use crate::app::watch_party_player::Observed;
use plx_owp::matching::Candidate;
use plx_owp::party::{HostError, Reads};

/// A player that does what it is told, at once.
#[derive(Default)]
struct Player { broken: bool, file: Option<PlayingFile>, open: bool, pos: i64, paused: bool, did: Vec<PlayerAction> }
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
    fn failed(&self) -> bool { self.broken }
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
fn in_the_hosts_lobby_the_title_is_loaded_and_held_until_it_starts() {
    let mut rig = Rig::new();
    rig.hear(&welcome(&state("42", 90_000, r#","lobby":true"#)), 1_000);
    rig.copy(Some("m1:42:9"), 2_000);
    assert_eq!(rig.ours.take_following(), [FollowEffect::Open]);
    assert_eq!(rig.ours.launch(9_000).unwrap().resume_ns, Some(90_000_000_000), "a lobby stands still");
    assert!(rig.ours.parked());
    assert_eq!((rig.ours.view().here, rig.ours.readiness()), (Here::NoMedia, ("buffering", 0)));
    rig.play("42", 90_000, 3_000);
    assert_eq!(rig.player.did, [PlayerAction::Pause]);
    rig.pump(3_100);
    assert_eq!(rig.ours.readiness(), ("ready", 100));
    assert_eq!(rig.ours.view().here, Here::NoMedia, "still waiting for the host");
    rig.pump(9_000);
    assert!(rig.player.did.len() == 1 && !rig.ours.started);
    rig.hear(&state("42", 90_000, ""), 10_000);
    rig.pump(10_016);
    assert!(!rig.ours.parked());
    assert_eq!(rig.player.did, [PlayerAction::Pause, PlayerAction::Play]);
    assert!(!rig.ours.started);
    rig.pump(10_100);
    assert!(rig.ours.started && rig.ours.take_following().is_empty(), "it plays what it held");
}

#[test]
fn a_host_that_starts_while_ours_still_loads_and_a_way_out_of_the_lobby() {
    let mut rig = Rig::new();
    rig.hear(&welcome(&state("42", 0, r#","lobby":true"#)), 1_000);
    rig.copy(Some("m1:42:9"), 2_000);
    rig.hear(&state("42", 0, ""), 2_500);
    rig.play("42", 1_500, 4_000);
    assert!(rig.ours.started && !rig.player.did.contains(&PlayerAction::Pause), "it just plays");
    let mut out = Rig::new();
    out.hear(&welcome(&state("42", 0, r#","lobby":true"#)), 1_000);
    out.copy(Some("m1:42:9"), 2_000);
    out.play("42", 0, 3_000);
    out.player.broken = true;
    out.pump(3_100);
    assert!(!out.ours.covered() && out.ours.readiness() == ("failed", 0), "the player's own page says why");
    (out.player.file, out.player.open) = (None, false);
    assert_eq!(out.pump(4_000), Some(End::Left));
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

/// A room of our own for title 42, which we have started once `Start` is pressed and our picture shows.
fn hosting() -> Rig {
    let mut adapter = WatchPartyAdapter::fixture();
    let me = Me { name: "Kaze".into(), uid: "abc".into(), ..Me::default() };
    adapter.fixture_mut().draws.push_back(0.5);
    Rig { ours: Together::host_of("m1", "42", 60_000, me, 7, 0, &mut adapter), adapter, player: Player::default() }
}
impl Rig {
    fn named(&mut self, key: &str, now: i64) {
        let title = json!({ "type": "state", "ratingKey": key, "guid": format!("plex://movie/{key}"), "title": format!("T{key}"), "pos": 0, "playing": false });
        self.adapter.fixture_mut().arrive(Arrival::Named { key: (7, self.ours.search), named: Some((title, 9)) });
        assert_eq!(self.pump(now), None);
    }
    fn last_said(&mut self, kind: &str) -> serde_json::Value {
        let sent = &self.adapter.fixture_mut().sent;
        serde_json::from_str(&sent.iter().rev().find(|(_, t)| t.contains(&format!("\"type\":\"{kind}\""))).expect("said").1).unwrap()
    }
}
const ALONE: &str = r#"{"type":"welcome","state":null,"peers":[],"host":true}"#;

#[test]
fn a_room_of_ours_waits_in_its_lobby_and_starts_with_our_picture() {
    for name_first in [true, false] {
        let mut rig = hosting();
        if name_first { rig.named("42", 500) }
        assert_eq!(rig.hear(ALONE, 1_000), None, "nobody has said anything there yet: it is ours");
        if !name_first { rig.named("42", 1_500) }
        let said = rig.last_said("state");
        assert_eq!((said["lobby"].as_bool(), said["pos"].as_i64(), said["ratingKey"].as_str()), (Some(true), Some(60_000), Some("42")));
        assert_eq!(rig.said("state"), 1);
        let view = rig.ours.view();
        assert_eq!((view.lobby, view.code.as_str()), (true, "550 000"));
        rig.hear(r#"{"type":"join","name":"Ana","thumb":"","host":false}"#, 2_000);
        rig.pump(20_000);
        assert_eq!(rig.said("state"), 1, "nothing plays yet: the clock is silent");
        assert_eq!(rig.ours.take_following(), [FollowEffect::Open], "ours loads behind the lobby, once");
        rig.play("42", 60_000, 20_100);
        rig.pump(20_200);
        assert_eq!((rig.player.did.as_slice(), rig.ours.readiness()), ([PlayerAction::Pause].as_slice(), ("ready", 100)));
        assert!(rig.ours.view().lobby && rig.ours.parked() && !rig.ours.covered(), "the page is the host's own, with its buttons");
        rig.ours.start();
        rig.ours.start();
        assert_eq!(rig.ours.take_following(), [FollowEffect::Show], "once");
        assert_eq!(rig.ours.launch(20_000).map(|l| (l.version, l.resume_ns)), Some((9, Some(60_000_000_000))));
        assert_eq!(rig.said("state"), 1, "the others wait for our picture");
        rig.play("42", 60_500, 25_000);
        assert_eq!(rig.said("state"), 1, "nor is our pause behind the lobby said");
        rig.pump(25_016);
        let said = rig.last_said("state");
        assert_eq!((said["lobby"].as_bool(), said["playing"].as_bool(), said["pos"].as_i64()), (Some(false), Some(true), Some(60_500)));
        assert!(!rig.ours.view().lobby);
    }
}

#[test]
fn the_room_comes_along_to_the_hosts_next_title() {
    let mut rig = hosting();
    rig.hear(ALONE, 1_000);
    rig.named("42", 1_500);
    rig.ours.start();
    rig.play("42", 60_000, 3_000);
    let before = rig.said("state");
    rig.play("43", 0, 9_000);
    rig.play("43", 1_000, 15_000);
    assert_eq!(rig.said("state"), before, "nothing is said of 43 under 42's name");
    rig.named("43", 15_500);
    let said = rig.last_said("state");
    assert_eq!((said["ratingKey"].as_str(), said["lobby"].as_bool(), said["pos"].as_i64()), (Some("43"), Some(false), Some(1_000)));
    (rig.player.file, rig.player.open) = (None, false);
    assert_eq!(rig.pump(17_000), Some(End::Left), "Back leaves");
}

#[test]
fn a_guest_asks_and_the_one_who_keeps_the_time_goes() {
    let mut rig = Rig::new();
    rig.hear(&welcome(&state("42", 60_000, "")), 1_000);
    rig.copy(Some("m1:42:9"), 1_000);
    rig.play("42", 60_000, 2_000);
    rig.ours.take_following();
    rig.ours.ask(false, 2);
    rig.pump(2_500);
    assert_eq!(rig.last_said("ask"), json!({ "type": "ask", "on": "42", "pick": 2, "prev": false }));
    rig.hear(r#"{"type":"ask","on":"42","pick":0,"prev":false,"from":"Leo"}"#, 3_000);
    assert!(rig.ours.take_following().is_empty(), "a guest doesn't answer");
    rig.hear(r#"{"type":"you-host"}"#, 4_000);
    rig.hear(r#"{"type":"ask","on":"41","pick":0,"prev":false,"from":"Leo"}"#, 5_000);
    assert!(rig.ours.take_following().is_empty(), "that was about the title before");
    rig.hear(r#"{"type":"ask","on":"42","pick":1,"prev":false,"from":"Leo"}"#, 6_000);
    rig.hear(r#"{"type":"ask","on":"42","pick":-1,"prev":true,"from":"Leo"}"#, 7_000);
    assert_eq!(rig.ours.take_following(), [FollowEffect::Go { prev: false, pick: 1 }, FollowEffect::Go { prev: true, pick: 0 }]);
}

#[test]
fn a_title_that_opened_early_is_sent_to_its_place_before_anyone_hears_of_it() {
    let mut rig = hosting();
    rig.hear(ALONE, 1_000);
    rig.named("42", 1_500);
    rig.ours.start();
    rig.play("42", 52_000, 5_000);
    assert_eq!(rig.player.did, [PlayerAction::Seek { position_ms: 60_000 }]);
    assert_eq!(rig.last_said("state")["lobby"].as_bool(), Some(true), "the others still wait");
    rig.pump(6_000);
    assert_eq!((rig.last_said("state")["lobby"].as_bool(), rig.last_said("state")["pos"].as_i64()), (Some(false), Some(60_000)));
    let mut guest = Rig::new();
    guest.hear(&welcome(&state("42", 60_000, "")), 1_000);
    guest.copy(Some("m1:42:9"), 1_000);
    guest.play("42", 54_000, 4_000);
    assert_eq!(guest.player.did, [PlayerAction::Seek { position_ms: 63_300 }], "where the clock is by now");
    guest.player.pos = 58_000; // it lands early all the same: once is enough here, the ticks see to the rest
    guest.pump(5_000);
    assert_eq!(guest.player.did.len(), 1);
}
