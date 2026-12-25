use super::*;

const PLAYING: Seen = Seen { pos: 60_000, paused: false, buffering: false, started: true, landed: true };

/// The messages are as `together.ts` and `worker.js` write them.
fn state(pos: i64, playing: bool, extra: &str) -> String {
    format!(r#"{{"type":"state","ratingKey":"84362","guid":"plex://episode/5d9","title":"Fool Night · Tansy","pos":{pos},"playing":{playing},"rate":1,"season":1,"episode":8{extra},"from":"Ana"}}"#)
}
fn welcome(host: bool, state: &str) -> String {
    format!(r#"{{"type":"welcome","state":{state},"peers":[{{"name":"Ana","thumb":"https://plex.tv/a","host":{}}}],"host":{host}}}"#, !host)
}
fn guest() -> Room {
    let mut room = Room::new("Kaze");
    hear(&mut room, &welcome(false, &state(50_000, true, "")), None, 0);
    room.opened(0);
    room
}
fn hear(room: &mut Room, text: &str, seen: Option<Seen>, now: i64) -> Vec<Out> {
    let mut out = Vec::new();
    room.receive(text, seen, now, &mut out);
    out
}
/// What a note says is not what these check.
fn acts(out: Vec<Out>) -> Vec<Out> { out.into_iter().filter(|o| !matches!(o, Out::Note(..))).collect() }
fn sent(out: &[Out], kind: &str) -> Option<Value> {
    out.iter().find_map(|o| if let Out::Send(v) = o { (v["type"] == kind).then(|| v.clone()) } else { None })
}

#[test]
fn a_welcome_says_who_is_here_what_plays_and_where() {
    let mut room = Room::new("Kaze");
    let out = hear(&mut room, &welcome(false, &state(50_000, true, "")), None, 1_000);
    assert_eq!(sent(&out, "caps"), Some(json!({ "type": "caps", "speed": true })));
    assert!(out.contains(&Out::Title));
    assert_eq!((room.host, room.peers.len(), room.thumb_of("Ana")), (false, 1, Some("https://plex.tv/a")));
    assert_eq!(room.position(4_000), Some(53_000), "carried on while it plays");
    let mut empty = Room::new("Kaze");
    hear(&mut empty, r#"{"type":"welcome","state":null,"peers":[],"host":true}"#, None, 0);
    assert!(empty.last.is_none() && empty.host, "a code nobody plays anything on");
}

#[test]
fn everyones_play_pause_and_seek_reach_our_player() {
    let mut room = guest();
    assert_eq!(acts(hear(&mut room, r#"{"type":"pause","pos":60500,"from":"Ana"}"#, Some(PLAYING), 20_000)), [Out::Pause]);
    assert_eq!(acts(hear(&mut room, r#"{"type":"pause","pos":64000,"from":"Ana"}"#, Some(PLAYING), 20_000)), [Out::Pause, Out::Seek(64_000)], "paused is the moment to line up");
    let paused = Seen { paused: true, ..PLAYING };
    assert_eq!(acts(hear(&mut room, r#"{"type":"pause","pos":64000,"from":"Ana"}"#, Some(paused), 20_000)), []);
    assert_eq!(acts(hear(&mut room, r#"{"type":"play","pos":64000,"from":"Ana"}"#, Some(paused), 20_000)), [Out::Play]);
    assert_eq!(acts(hear(&mut room, r#"{"type":"seek","pos":900000,"from":"Ana"}"#, Some(PLAYING), 20_000)), [Out::Seek(900_000)]);
    assert_eq!(acts(hear(&mut room, r#"{"type":"seek","pos":900000,"from":"Ana"}"#, None, 20_000)), [], "nothing plays here yet");
}

#[test]
fn our_presses_are_said_and_a_tick_on_its_way_does_not_undo_them() {
    let mut room = guest();
    let mut out = Vec::new();
    room.press(Press::Pause, PLAYING, 30_000, &mut out);
    assert_eq!(sent(&out, "pause"), Some(json!({ "type": "pause", "pos": 60_000 })));
    let paused = Seen { paused: true, ..PLAYING };
    assert_eq!(acts(hear(&mut room, &state(61_000, true, ""), Some(paused), 32_000)), [], "the clock had not heard yet");
    assert_eq!(acts(hear(&mut room, &state(65_000, true, ""), Some(paused), 36_000)), [Out::Play], "it goes on: so do we");
}

#[test]
fn only_a_lasting_gap_is_seeked_away_once_the_stream_has_settled() {
    let mut room = guest();
    let far = |room: &mut Room, now| acts(hear(room, &state(80_000, true, ""), Some(PLAYING), now));
    assert_eq!(far(&mut room, 5_000), [], "still settling");
    assert_eq!(far(&mut room, 10_000), [], "once can be a hiccup");
    assert_eq!(far(&mut room, 15_000), [Out::Seek(80_300)], "ahead, for the time it takes to land");
    assert_eq!(far(&mut room, 20_000), [], "and it settles again");
    let mut near = guest();
    for now in [10_000, 15_000, 20_000] {
        assert_eq!(acts(hear(&mut near, &state(61_400, true, ""), Some(PLAYING), now)), [], "a second is lived with");
    }
}

#[test]
fn small_gaps_are_closed_where_seeks_land_and_left_where_they_do_not() {
    let mut room = guest();
    let at = |room: &mut Room, clock: i64, now| acts(hear(room, &state(clock, true, ""), Some(PLAYING), now));
    assert_eq!((at(&mut room, 64_000, 10_000), at(&mut room, 64_000, 15_000)), (vec![], vec![Out::Seek(64_300)]));
    assert_eq!((at(&mut room, 62_000, 25_000), at(&mut room, 62_000, 30_000)), (vec![], vec![Out::Seek(64_300)]), "two seconds short: aimed that much further");
    assert_eq!((at(&mut room, 60_300, 40_000), at(&mut room, 60_300, 45_000)), (vec![], vec![]), "there");
    let mut early = guest(); // every seek lands on the keyframe before
    let mut seeks = 0;
    for now in (10_000..200_000).step_by(5_000) { seeks += at(&mut early, 65_000, now).len() }
    assert_eq!(seeks, 2, "it gives up");
    assert_eq!(acts(hear(&mut early, r#"{"type":"pause","pos":64000,"from":"Ana"}"#, Some(PLAYING), 210_000)), [Out::Pause], "nor does it line up");
    assert_eq!((at(&mut early, 80_000, 220_000).len(), at(&mut early, 80_000, 225_000).len()), (0, 1), "a large gap still is one");
}

#[test]
fn the_clock_says_where_it_landed_when_it_is_elsewhere() {
    let mut room = guest();
    hear(&mut room, r#"{"type":"you-host"}"#, Some(PLAYING), 20_000);
    let step = |room: &mut Room, seen, now| { let mut out = Vec::new(); room.step(Some(seen), now, &mut out); sent(&out, "seek").map(|v| v["pos"].as_i64().unwrap()) };
    let mut out = Vec::new();
    room.press(Press::Seek(100_000), PLAYING, 21_000, &mut out);
    let away = Seen { pos: 100_000, landed: false, ..PLAYING };
    assert_eq!(step(&mut room, away, 21_100), None);
    let early = Seen { pos: 94_000, ..PLAYING };
    assert_eq!(step(&mut room, early, 22_000), None, "just landed");
    assert_eq!(step(&mut room, Seen { pos: 95_000, ..PLAYING }, 23_000), Some(95_000));
    assert_eq!(step(&mut room, early, 25_000), None, "said once");
    room.press(Press::Seek(200_000), PLAYING, 30_000, &mut out);
    assert_eq!(step(&mut room, Seen { pos: 200_000, landed: false, ..PLAYING }, 30_100), None);
    assert_eq!(step(&mut room, Seen { pos: 200_000, ..PLAYING }, 31_000), None);
    assert_eq!(step(&mut room, Seen { pos: 201_000, ..PLAYING }, 32_000), None, "near enough");
    // a new speed reloads the stream
    room.rate = 1.25;
    assert_eq!(step(&mut room, Seen { pos: 210_000, ..PLAYING }, 40_000), None);
    assert_eq!(step(&mut room, Seen { pos: 206_000, landed: false, ..PLAYING }, 40_500), None);
    assert_eq!(step(&mut room, Seen { pos: 206_000, ..PLAYING }, 41_500), None);
    assert_eq!(step(&mut room, Seen { pos: 207_300, ..PLAYING }, 42_600), Some(207_300));
}

#[test]
fn the_room_waits_for_who_buffers_and_not_for_ever() {
    let mut room = guest();
    let wait = |on: bool| format!(r#"{{"type":"wait","on":{on},"pos":1,"from":"Ana"}}"#);
    let paused = Seen { paused: true, ..PLAYING };
    assert_eq!(acts(hear(&mut room, &wait(true), Some(PLAYING), 20_000)), [Out::Pause]);
    assert_eq!(acts(hear(&mut room, &state(60_000, true, ""), Some(paused), 25_000)), [], "ticks stand back meanwhile");
    assert_eq!(acts(hear(&mut room, &wait(false), Some(paused), 26_000)), [Out::Play]);
    hear(&mut room, &wait(true), Some(PLAYING), 40_000);
    let mut out = Vec::new();
    room.step(Some(paused), 69_000, &mut out);
    assert_eq!(acts(std::mem::take(&mut out)), []);
    room.step(Some(paused), 70_000, &mut out);
    assert_eq!(acts(out), [Out::Play], "gave up waiting");
    hear(&mut room, &wait(true), Some(PLAYING), 80_000);
    assert_eq!(acts(hear(&mut room, r#"{"type":"leave","name":"Ana"}"#, Some(paused), 81_000)), [Out::Play], "gone mid-buffer");
}

#[test]
fn our_own_buffering_is_said_once_it_lasts_and_taken_back() {
    let mut room = guest();
    let slow = Seen { buffering: true, ..PLAYING };
    let step = |room: &mut Room, seen, now| { let mut out = Vec::new(); room.step(Some(seen), now, &mut out); sent(&out, "wait").map(|v| v["on"].clone()) };
    assert_eq!(step(&mut room, slow, 20_000), None);
    assert_eq!(step(&mut room, slow, 21_000), Some(json!(true)));
    assert_eq!(step(&mut room, slow, 22_000), None, "said once");
    assert_eq!(step(&mut room, PLAYING, 23_000), Some(json!(false)));
}

#[test]
fn the_clock_can_come_to_us_and_the_room_goes_on() {
    let mut room = guest();
    let out = hear(&mut room, r#"{"type":"you-host"}"#, Some(PLAYING), 20_000);
    assert!(room.host && out.contains(&Out::Title));
    let mut out = Vec::new();
    room.step(Some(PLAYING), 20_000, &mut out);
    let tick = sent(&out, "state").expect("our tick");
    assert_eq!((&tick["pos"], &tick["playing"], &tick["title"], &tick["guid"]), (&json!(60_000), &json!(true), &json!("Fool Night · Tansy"), &json!("plex://episode/5d9")));
    assert!(tick.get("from").is_none());
    out.clear();
    room.step(Some(PLAYING), 23_000, &mut out);
    assert_eq!(sent(&out, "state"), None, "every five seconds");
}

#[test]
fn a_new_title_or_the_lobbys_end_is_looked_at_again() {
    let mut room = Room::new("Kaze");
    hear(&mut room, &welcome(false, &state(0, false, r#","lobby":true"#)), None, 0);
    assert!(room.last.as_ref().is_some_and(|s| s.lobby));
    assert_eq!(acts(hear(&mut room, &state(0, false, r#","lobby":true"#), None, 5_000)), []);
    assert_eq!(acts(hear(&mut room, &state(0, true, ""), None, 9_000)), [Out::Title], "started");
    let other = r#"{"type":"state","ratingKey":"84363","guid":"plex://episode/5da","title":"Next","pos":0,"playing":true,"from":"Ana"}"#;
    assert_eq!(acts(hear(&mut room, other, Some(PLAYING), 20_000)), [Out::Title]);
    let elsewhere = r#"{"type":"state","ratingKey":"9","guid":"plex://episode/5da","title":"Next","pos":5000,"playing":true,"from":"Ana"}"#;
    assert!(!hear(&mut room, elsewhere, None, 21_000).contains(&Out::Title), "the same title in another library");
}

#[test]
fn one_speed_for_the_room_and_normal_for_who_cannot_change_it() {
    let mut room = guest();
    let mut out = Vec::new();
    room.pick_rate(1.5, &mut out);
    assert_eq!((sent(&out, "speed"), room.rate), (None, 1.0), "Ana hasn't said she can");
    hear(&mut room, r#"{"type":"caps","speed":true,"from":"Ana"}"#, None, 0);
    room.pick_rate(1.5, &mut out);
    assert!(sent(&out, "speed").is_some_and(|v| v["rate"] == 1.5) && out.contains(&Out::Rate(1.5)));
    assert_eq!(acts(hear(&mut room, r#"{"type":"speed","rate":1.25,"from":"Ana"}"#, Some(PLAYING), 0)), [Out::Rate(1.25)]);
    // as the clock: a TV that joins and says nothing sends the room back to 1x
    room.host = true;
    hear(&mut room, r#"{"type":"join","name":"Sala","thumb":"","host":false}"#, None, 10_000);
    out.clear();
    room.step(None, 12_900, &mut out);
    assert_eq!(sent(&out, "speed"), None);
    room.step(None, 13_000, &mut out);
    assert!(sent(&out, "speed").is_some_and(|v| v["rate"] == 1.0 && v["why"] == "Sala"));
}

#[test]
fn nonsense_from_the_wire_changes_nothing() {
    let mut room = guest();
    for text in ["", "null", "[]", "{}", r#"{"type":7}"#, r#"{"type":"state"}"#, r#"{"type":"seek","from":"Ana"}"#, r#"{"type":"seek","pos":"x"}"#, r#"{"type":"later","x":1}"#] {
        assert_eq!(acts(hear(&mut room, text, Some(PLAYING), 20_000)), [], "{text}");
    }
    assert_eq!(room.position(0), Some(50_000));
}

#[test]
fn who_left_is_still_known_by_their_picture() {
    let mut room = Room::new("Me");
    hear(&mut room, r#"{"type":"join","name":"Ana","thumb":"https://p/a","host":false}"#, None, 0);
    hear(&mut room, r#"{"type":"leave","name":"Ana"}"#, None, 1_000);
    assert_eq!((room.peers.len(), room.thumb_of("Ana"), room.thumb_of("Leo")), (0, Some("https://p/a"), None));
}
