//! PlxTizen fork: **the rules of a Watch together room** (plx-tizen `src/together.ts`, and the follow rules of
//! `src/ui/player.ts`), without the network and without the player. The relay (`together/worker.js`) only passes messages on; one
//! member's player is the room's clock and says its position every five seconds. The Samsung, Windows and Android apps speak the
//! same messages, so a change here has to stay in step with them. docs/lg/F-protocol.md in plx-tizen.
use serde_json::{json, Value};
use std::collections::BTreeMap;

const TICK_MS: i64 = 5_000;
/// After our own press, a tick already on its way mustn't undo it.
const LOCAL_GRACE_MS: i64 = 4_000;
/// After a start or a seek the stream settles before drift is judged.
const SETTLE_MS: i64 = 6_000;
/// Drift past this on two ticks in a row is a seek while our seeks land where they are sent ([`Room::exact`]).
const FINE_DRIFT_MS: i64 = 1_500;
/// How long our player takes to land, until it has been measured, and at most.
const LEAD_MS: i64 = 300;
const LEAD_MAX_MS: i64 = 6_000;
/// So many small corrections in a row that didn't get us there: seeks aren't exact here, and the coarse rule stands.
const FINE_TRIES: u32 = 2;
/// The clock landed this far from where the others are: it says where it really is.
const RESAY_MS: i64 = 2_000;
/// ... once its player has shown it for so long.
const LANDED_MS: i64 = 1_000;
/// Drift past this on two ticks in a row is a seek, whatever our seeks are like. A speed change reloads the stream on LG, so there is no catching up
/// a little faster as Windows does: like the Samsung TV, it lives with less.
const SEEK_DRIFT_MS: i64 = 8_000;
/// Paused is the cheap moment to line up.
const LINE_UP_MS: i64 = 1_500;
const WAIT_AFTER_MS: i64 = 1_000;
/// A `wait` whose end never came stops holding the room after this.
const WAIT_MAX_MS: i64 = 30_000;
/// A newcomer who hasn't said it can change speed by then can't.
const CAPS_MS: i64 = 3_000;
const NORMAL: f64 = 1.0;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Peer {
    pub name: String,
    pub thumb: String,
    pub host: bool,
}

/// The clock's latest word: what plays, and where.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct State {
    pub rating_key: String,
    pub guid: String,
    pub title: String,
    pub pos: i64,
    pub playing: bool,
    /// The host is still in its lobby: the title is picked, nothing has started.
    pub lobby: bool,
    pub season: Option<i64>,
    pub episode: Option<i64>,
    pub from: String,
    /// As it came, for when we take the clock over: the poster, the art and the rest go on as they are.
    raw: Value,
    /// Our time when it came.
    at: i64,
}

impl State {
    pub(crate) fn read(v: &Value, now: i64) -> Option<State> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        let state = State {
            rating_key: text("ratingKey"),
            guid: text("guid"),
            title: text("title"),
            pos: number(v, "pos")? as i64,
            playing: v.get("playing").and_then(Value::as_bool).unwrap_or(false),
            lobby: v.get("lobby").and_then(Value::as_bool).unwrap_or(false),
            season: number(v, "season").map(|n| n as i64),
            episode: number(v, "episode").map(|n| n as i64),
            from: text("from"),
            raw: v.clone(),
            at: now,
        };
        (!state.rating_key.is_empty() || !state.guid.is_empty()).then_some(state)
    }

    /// The poster (`thumb`) or the backdrop (`art`): a path on the server of whoever keeps the time.
    pub(crate) fn picture(&self, key: &str) -> String { self.raw.get(key).and_then(Value::as_str).unwrap_or_default().to_owned() }

    /// What the relay is told of it.
    pub(crate) fn word(&self) -> Value { self.raw.clone() }

    /// The same title: the same key (one library), or the same catalogue id (two).
    pub(crate) fn same_title(&self, other: &State) -> bool {
        self.rating_key == other.rating_key || (!self.guid.is_empty() && self.guid == other.guid)
    }
}

fn number(v: &Value, key: &str) -> Option<f64> { v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite()) }

/// What our player shows right now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Seen {
    pub pos: i64,
    pub paused: bool,
    pub buffering: bool,
    /// It has shown a picture of this title.
    pub started: bool,
    /// No seek or reload is on its way: `pos` is what is on the screen.
    pub landed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Press {
    Play,
    Pause,
    Seek(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Out {
    Send(Value),
    Play,
    Pause,
    Seek(i64),
    Rate(f64),
    /// A note in the corner, and who it is about.
    Note(Option<String>, String),
    /// A guest asks for the episode before, or that one of the ones after (0: the next).
    Go { prev: bool, pick: usize },
    /// The room is on another title, or its lobby opened or closed: look again at what to play.
    Title,
}

#[derive(Default)]
pub(crate) struct Room {
    pub me: String,
    pub peers: Vec<Peer>,
    /// Who left last: the note that says so wants their picture.
    left: Option<Peer>,
    /// We keep the time.
    pub host: bool,
    pub last: Option<State>,
    pub rate: f64,
    /// How far each has loaded the title while the host is in its lobby: status, percent.
    pub loading: BTreeMap<String, (String, i64)>,
    /// We keep the time and went on to a title whose name isn't known yet: nothing is said of where it is until it is.
    pub unnamed: bool,
    caps: BTreeMap<String, bool>,
    /// Newcomers whose word on speed is awaited, until when.
    caps_due: Vec<(String, i64)>,
    waiting_for: Vec<String>,
    wait_until: i64,
    /// We paused because someone else buffers.
    wait_paused: bool,
    wait_sent: bool,
    buffering_since: Option<i64>,
    last_local: Option<i64>,
    settle_until: i64,
    strikes: u32,
    next_tick: i64,
    /// Our seeks don't land where they are sent (learned): only [`SEEK_DRIFT_MS`] is worth one.
    coarse: bool,
    fine_tries: u32,
    /// How far ahead of the clock our last seek was aimed, for the time it takes to land.
    aimed: Option<i64>,
    /// We keep the time and seeked or changed the speed: where the others think we are, from when.
    said: Option<(i64, i64)>,
    landed_since: Option<i64>,
    /// The speed at the last [`Self::step`].
    rate_was: f64,
}

impl Room {
    pub(crate) fn new(me: &str) -> Room { Room { me: me.to_owned(), rate: NORMAL, rate_was: NORMAL, ..Room::default() } }

    /// Where the room is now: the clock's last word, carried on while it plays.
    pub(crate) fn position(&self, now: i64) -> Option<i64> {
        let last = self.last.as_ref()?;
        let since = if last.playing && !last.lobby { ((now - last.at).max(0) as f64 * self.rate) as i64 } else { 0 };
        Some(last.pos + since)
    }

    pub(crate) fn thumb_of(&self, name: &str) -> Option<&str> {
        self.peers.iter().chain(&self.left).find(|p| p.name == name).map(|p| p.thumb.as_str()).filter(|t| !t.is_empty())
    }

    /// Who here can't change speed, or none.
    fn no_speed(&self) -> Option<String> {
        self.peers.iter().find(|p| self.caps.get(&p.name) != Some(&true)).map(|p| p.name.clone())
    }

    fn say_caps(&self, out: &mut Vec<Out>) { out.push(Out::Send(json!({ "type": "caps", "speed": true }))); }

    fn set_rate(&mut self, rate: f64, why: Option<&str>, out: &mut Vec<Out>) {
        self.fine_tries = 0;
        self.rate = rate;
        let mut said = json!({ "type": "speed", "rate": rate });
        if let Some(why) = why { said["why"] = json!(why); }
        out.push(Out::Send(said));
        out.push(Out::Rate(rate));
        out.push(self.speed_note(rate, why, &self.me));
    }

    fn speed_note(&self, rate: f64, why: Option<&str>, from: &str) -> Out {
        match why.filter(|w| !w.is_empty()) {
            Some(why) => Out::Note(Some(why.to_owned()), words::back_to_normal(why)),
            None => Out::Note(Some(from.to_owned()), words::set_speed(from, rate)),
        }
    }

    /// The viewer picked a speed: for everyone, if everyone can.
    pub(crate) fn pick_rate(&mut self, rate: f64, out: &mut Vec<Out>) {
        match self.no_speed() {
            Some(who) => out.push(Out::Note(Some(who.clone()), words::no_speed(&who))),
            None => self.set_rate(rate, None, out),
        }
    }

    /// The viewer's own play, pause or seek. The app does it to our player; the room hears of it here.
    pub(crate) fn press(&mut self, press: Press, seen: Seen, now: i64, out: &mut Vec<Out>) {
        if !seen.started { return }
        self.last_local = Some(now);
        self.strikes = 0;
        let me = self.me.clone();
        let (kind, pos, note) = match press {
            Press::Play => { self.settle_until = now + SETTLE_MS; self.wait_paused = false; ("play", seen.pos, words::resumed(&me)) }
            Press::Pause => { self.wait_paused = false; ("pause", seen.pos, words::paused(&me)) }
            Press::Seek(to) => { self.settle_until = now + SETTLE_MS; self.said = self.host.then_some((to, now)); ("seek", to, words::skipped(&me, to, to > seen.pos)) }
        };
        out.push(Out::Send(json!({ "type": kind, "pos": pos })));
        out.push(Out::Note(Some(me), note));
    }

    /// One message from the relay. `seen`: our player, when it is on the room's title.
    pub(crate) fn receive(&mut self, text: &str, seen: Option<Seen>, now: i64, out: &mut Vec<Out>) {
        let Ok(v) = serde_json::from_str::<Value>(text) else { return };
        let word = |key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        let from = word("from");
        match v.get("type").and_then(Value::as_str).unwrap_or_default() {
            "welcome" => {
                self.peers = v.get("peers").and_then(Value::as_array).into_iter().flatten().map(peer).collect();
                self.host = v.get("host").and_then(Value::as_bool).unwrap_or(false);
                self.waiting_for.clear();
                self.wait_sent = false;
                self.say_caps(out);
                if let Some(state) = v.get("state").and_then(|s| State::read(s, now)) {
                    if let Some(rate) = number(&state.raw, "rate") { self.rate = rate }
                    self.last = Some(state);
                }
                out.push(Out::Title);
            }
            "you-host" => {
                self.host = true;
                self.next_tick = now;
                // the clock came to us in the host's lobby: the room goes on with us
                if let Some(last) = &mut self.last { last.lobby = false; last.raw["lobby"] = json!(false); }
                out.push(Out::Note(None, words::you_keep_time().to_owned()));
                out.push(Out::Title);
            }
            "host" => { let name = word("name"); self.peers.iter_mut().for_each(|p| p.host = p.name == name); }
            "join" => {
                let newcomer = peer(&v);
                out.push(Out::Note(Some(newcomer.name.clone()), words::joined(&newcomer.name)));
                self.caps_due.push((newcomer.name.clone(), now + CAPS_MS));
                self.peers.push(newcomer);
                self.say_caps(out);
            }
            "leave" => {
                let name = word("name");
                if let Some(i) = self.peers.iter().position(|p| p.name == name) { self.left = Some(self.peers.remove(i)); }
                self.loading.remove(&name);
                self.caps.remove(&name);
                self.wait_for(&name, false, seen, now, out); // gone while buffering: don't wait for them
                out.push(Out::Note(Some(name.clone()), words::left(&name)));
            }
            "caps" => {
                let speed = v.get("speed").and_then(Value::as_bool).unwrap_or(false);
                self.caps.insert(from.clone(), speed);
                if !speed && self.host && self.rate != NORMAL { self.set_rate(NORMAL, Some(&from), out) }
            }
            "speed" => {
                self.rate = number(&v, "rate").filter(|r| *r > 0.0).unwrap_or(NORMAL);
                out.push(Out::Rate(self.rate));
                let why = word("why");
                out.push(self.speed_note(self.rate, Some(why.as_str()), &from));
            }
            "ready" => { self.loading.insert(from, (word("status"), number(&v, "pct").unwrap_or(0.0) as i64)); }
            "state" => {
                let Some(state) = State::read(&v, now) else { return };
                if let Some(rate) = number(&v, "rate").filter(|r| *r > 0.0 && *r != self.rate) {
                    self.rate = rate; // caught up from a tick: no note
                    out.push(Out::Rate(rate));
                }
                let news = self.last.as_ref().is_none_or(|last| !last.same_title(&state) || last.lobby != state.lobby);
                self.last = Some(state.clone());
                if news { out.push(Out::Title) } else if let Some(seen) = seen.filter(|s| s.started && !self.host && !state.lobby) {
                    self.tick(&state, seen, now, out);
                }
            }
            kind @ ("play" | "pause" | "seek") => {
                let (Some(pos), Some(seen)) = (number(&v, "pos").map(|p| p as i64), seen.filter(|s| s.started)) else { return };
                if let Some(last) = &mut self.last { // the room's place, for whoever opens the title next
                    (last.pos, last.at) = (pos, now);
                    if kind != "seek" { last.playing = kind == "play" }
                }
                match kind {
                    "pause" => if !seen.paused {
                        out.push(Out::Pause);
                        out.push(Out::Note(Some(from.clone()), words::paused(&from)));
                        self.line_up(pos, seen.pos, out);
                    },
                    "play" => if seen.paused {
                        out.push(Out::Play);
                        self.settle_until = now + SETTLE_MS;
                        self.wait_paused = false;
                        out.push(Out::Note(Some(from.clone()), words::resumed(&from)));
                    },
                    _ => {
                        out.push(Out::Seek(pos));
                        self.settle_until = now + SETTLE_MS;
                        (self.aimed, self.fine_tries, self.said) = (Some(0), 0, self.host.then_some((pos, now)));
                        out.push(Out::Note(Some(from.clone()), words::skipped(&from, pos, pos > seen.pos)));
                    }
                }
            }
            "wait" => self.wait_for(&from, v.get("on").and_then(Value::as_bool).unwrap_or(false), seen, now, out),
            // a late ask about an earlier title is dropped
            "ask" if self.host && self.last.as_ref().is_some_and(|last| last.rating_key == word("on")) => {
                let prev = v.get("prev").and_then(Value::as_bool).unwrap_or(false);
                if let Some(pick) = number(&v, "pick").map(|n| n as i64).filter(|n| prev || *n >= 0) {
                    out.push(Out::Go { prev, pick: pick.max(0) as usize });
                }
            }
            _ => {} // anything newer than us is not ours to guess at
        }
    }

    /// The clock's tick steers us, unless we have just acted ourselves or someone buffers.
    fn tick(&mut self, state: &State, seen: Seen, now: i64, out: &mut Vec<Out>) {
        let acted = self.last_local.is_some_and(|at| now - at <= LOCAL_GRACE_MS);
        if acted || !self.waiting_for.is_empty() || self.wait_sent { return }
        let drift = state.pos - seen.pos;
        plx_base::eventlog::log(&format!("together: {drift} ms behind the clock"));
        match (state.playing, seen.paused) {
            (false, false) => {
                out.push(Out::Pause);
                self.line_up(state.pos, seen.pos, out);
            }
            (true, true) => {
                out.push(Out::Play);
                self.settle_until = now + SETTLE_MS;
                self.strikes = 0;
            }
            (true, false) if seen.buffering || now < self.settle_until => self.strikes = 0,
            (true, false) if drift.abs() <= FINE_DRIFT_MS => (self.strikes, self.fine_tries) = (0, 0),
            (true, false) => {
                self.strikes += 1;
                if self.strikes >= 2 {
                    self.strikes = 0;
                    if drift.abs() <= SEEK_DRIFT_MS {
                        // a changed speed reloads the stream, which lands on a keyframe
                        if self.coarse || self.rate != NORMAL { return }
                        if self.fine_tries >= FINE_TRIES {
                            plx_base::eventlog::log("together: small corrections don't land here: leaving it at that");
                            self.coarse = true;
                            return;
                        }
                        self.fine_tries += 1;
                    }
                    // what our last seek missed by is what the landing takes
                    let lead = self.aimed.filter(|_| drift.abs() <= LEAD_MAX_MS).map_or(LEAD_MS, |aimed| (aimed + drift).clamp(0, LEAD_MAX_MS));
                    self.aimed = Some(lead);
                    self.settle_until = now + SETTLE_MS;
                    out.push(Out::Seek(state.pos + (lead as f64 * self.rate) as i64));
                }
            }
            (false, true) => {}
        }
    }

    /// Paused is the cheap moment to line up, unless our seeks would land further off.
    fn line_up(&self, to: i64, from: i64, out: &mut Vec<Out>) {
        let off = (to - from).abs();
        if off > SEEK_DRIFT_MS || (off > LINE_UP_MS && !self.coarse && self.rate == NORMAL) { out.push(Out::Seek(to)) }
    }

    /// We keep the time and our player landed elsewhere than the others were told: they hear where it is.
    fn resay(&mut self, seen: Seen, now: i64, out: &mut Vec<Out>) {
        if !seen.landed || seen.buffering { self.landed_since = None; return }
        let since = *self.landed_since.get_or_insert(now);
        let Some((pos, at)) = self.said.filter(|(_, at)| now - since.max(*at) >= LANDED_MS) else { return };
        self.said = None;
        if !self.host || seen.paused { return }
        let off = seen.pos - (pos + ((now - at) as f64 * self.rate) as i64);
        plx_base::eventlog::log(&format!("together: landed {off} ms from where the others are"));
        if off.abs() > RESAY_MS { out.push(Out::Send(json!({ "type": "seek", "pos": seen.pos }))) }
    }

    /// Someone buffers: pause until everyone who did has caught up.
    fn wait_for(&mut self, who: &str, on: bool, seen: Option<Seen>, now: i64, out: &mut Vec<Out>) {
        let known = self.waiting_for.iter().position(|w| w == who);
        match (on, known) {
            (true, None) => self.waiting_for.push(who.to_owned()),
            (false, Some(i)) => { self.waiting_for.remove(i); }
            _ => {}
        }
        if !self.waiting_for.is_empty() {
            self.wait_until = now + WAIT_MAX_MS;
            if on && seen.is_some_and(|s| s.started && !s.paused) {
                self.wait_paused = true;
                out.push(Out::Pause);
                out.push(Out::Note(Some(who.to_owned()), words::waiting_for(who)));
            }
        } else if std::mem::take(&mut self.wait_paused) {
            if seen.is_some_and(|s| s.paused) {
                self.settle_until = now + SETTLE_MS;
                out.push(Out::Play);
            }
            if known.is_some() { out.push(Out::Note(Some(who.to_owned()), words::caught_up(who))) }
        }
    }

    /// One look at the clock: our tick when we keep the time, our buffering, the waits that ran out.
    pub(crate) fn step(&mut self, seen: Option<Seen>, now: i64, out: &mut Vec<Out>) {
        if !self.waiting_for.is_empty() && now >= self.wait_until {
            self.waiting_for.clear();
            self.wait_for("", false, seen, now, out);
        }
        let due: Vec<String> = self.caps_due.iter().filter(|(_, at)| now >= *at).map(|(who, _)| who.clone()).collect();
        self.caps_due.retain(|(_, at)| now < *at);
        for who in due {
            let silent = self.caps.get(&who) != Some(&true) && self.peers.iter().any(|p| p.name == who);
            if silent && self.host && self.rate != NORMAL { self.set_rate(NORMAL, Some(&who), out) }
        }
        let Some(seen) = seen.filter(|s| s.started) else {
            self.buffering_since = None;
            return;
        };
        if std::mem::replace(&mut self.rate_was, self.rate) != self.rate {
            // the stream reloads for it, and may land elsewhere
            (self.said, self.aimed, self.settle_until) = (self.host.then_some((seen.pos, now)), None, now + SETTLE_MS);
        }
        self.resay(seen, now, out);
        if seen.buffering && (!seen.paused || self.wait_sent) {
            let since = *self.buffering_since.get_or_insert(now);
            if !self.wait_sent && now - since >= WAIT_AFTER_MS { self.say_wait(true, seen.pos, now, out) }
        } else {
            self.buffering_since = None;
            if self.wait_sent { self.say_wait(false, seen.pos, now, out) }
        }
        if self.host && !self.unnamed && now >= self.next_tick {
            self.next_tick = now + TICK_MS;
            if let Some(last) = &mut self.last {
                (last.pos, last.playing, last.at) = (seen.pos, !seen.paused, now);
                for (key, value) in [("type", json!("state")), ("pos", json!(seen.pos)), ("playing", json!(!seen.paused)), ("rate", json!(self.rate))] {
                    last.raw[key] = value;
                }
                if let Some(raw) = last.raw.as_object_mut() { raw.remove("from"); }
                out.push(Out::Send(last.raw.clone()));
            }
        }
    }

    fn say_wait(&mut self, on: bool, pos: i64, now: i64, out: &mut Vec<Out>) {
        self.wait_sent = on;
        self.last_local = Some(now); // the clock's paused ticks mustn't stop us right as we catch up
        out.push(Out::Send(json!({ "type": "wait", "on": on, "pos": pos })));
    }

    /// The title we play for the room, as [`State`] reads it: said at once while it waits in the lobby, else with the next tick.
    pub(crate) fn name(&mut self, title: Value, now: i64, out: &mut Vec<Out>) {
        self.unnamed = false;
        self.next_tick = now;
        self.last = State::read(&title, now);
        if let Some(last) = self.last.as_ref().filter(|last| last.lobby) { out.push(Out::Send(last.word())) }
    }

    /// A guest's previous, next or episode: asked of the clock, which plays it for everyone.
    pub(crate) fn ask(&self, prev: bool, pick: usize, out: &mut Vec<Out>) {
        let Some(last) = &self.last else { return };
        let pick = if prev { -1 } else { pick as i64 };
        out.push(Out::Send(json!({ "type": "ask", "on": last.rating_key, "pick": pick, "prev": prev })));
        if let Some(host) = self.peers.iter().find(|p| p.host) { out.push(Out::Note(Some(host.name.clone()), words::waiting_for(&host.name))) }
    }

    /// Our player shows the title, `pos` from where it should start: opening one lands on a keyframe, up to several seconds early.
    pub(crate) fn start_at(&self, pos: i64, now: i64) -> Option<i64> {
        let lobby = self.last.as_ref().is_some_and(|last| last.lobby);
        if self.unnamed || self.rate != NORMAL || (self.host && !lobby) { return None }
        let to = self.position(now)? + if self.host { 0 } else { LEAD_MS };
        ((to - pos).abs() > FINE_DRIFT_MS).then_some(to)
    }

    /// Our player opened the room's title: drift is judged once it has settled. The clock's lobby is over: the others start with our
    /// picture, not with the press, which our player takes a few seconds to answer.
    pub(crate) fn opened(&mut self, now: i64) {
        if let Some(last) = self.last.as_mut().filter(|last| self.host && last.lobby) {
            last.lobby = false;
            last.raw["lobby"] = json!(false);
        }
        self.settle_until = now + SETTLE_MS;
        (self.strikes, self.wait_sent, self.wait_paused, self.buffering_since, self.last_local) = (0, false, false, None, None);
        (self.coarse, self.fine_tries, self.aimed, self.said, self.landed_since) = (false, 0, None, None, None);
        self.next_tick = now;
    }
}

fn peer(v: &Value) -> Peer {
    let text = |key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    Peer { name: text("name"), thumb: text("thumb"), host: v.get("host").and_then(Value::as_bool).unwrap_or(false) }
}

/// The Samsung app's words (`main.ts`, `player.ts`, `i18n-es.ts`).
pub(crate) mod words {
    fn es() -> bool { plx_os::i18n::current().language() == plx_os::i18n::Language::Es }
    fn say(name: &str, en: &str, es_: &str) -> String { (if es() { es_ } else { en }).replace("{name}", name) }
    fn time(ms: i64) -> String { plx_ui::fmt::clock(ms) }
    pub fn joined(name: &str) -> String { say(name, "{name} joined", "{name} se unió") }
    pub fn left(name: &str) -> String { say(name, "{name} left", "{name} salió") }
    pub fn paused(name: &str) -> String { say(name, "{name} paused", "{name} pausó") }
    pub fn resumed(name: &str) -> String { say(name, "{name} resumed", "{name} reanudó") }
    pub fn skipped(name: &str, to: i64, ahead: bool) -> String {
        let (en, es_) = if ahead { ("{name} skipped ahead to {time}", "{name} adelantó a {time}") } else { ("{name} went back to {time}", "{name} retrocedió a {time}") };
        say(name, en, es_).replace("{time}", &time(to))
    }
    pub fn waiting_for(name: &str) -> String { say(name, "Waiting for {name}…", "Esperando a {name}…") }
    pub fn caught_up(name: &str) -> String { say(name, "{name} caught up", "{name} ya se puso al día") }
    pub fn set_speed(name: &str, rate: f64) -> String {
        let speed = if rate == 1.0 { plx_os::i18n::msg::widgets_speed_normal().to_owned() } else { plx_media::player::rate_name((rate * 1000.0).round() as i32) };
        say(name, "{name} set the speed to {speed}", "{name} puso la velocidad en {speed}").replace("{speed}", &speed)
    }
    pub fn back_to_normal(name: &str) -> String {
        say(name, "Back to Normal speed: {name} can't change it", "Velocidad normal de nuevo: {name} no puede cambiarla")
    }
    pub fn no_speed(name: &str) -> String { say(name, "{name} can't change the speed", "{name} no puede cambiar la velocidad") }
    pub fn you_keep_time() -> &'static str { if es() { "Ahora la sala te sigue a ti" } else { "The room follows you now" } }
    pub fn watching_with(peers: &[super::Peer]) -> String {
        let names = peers.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
        match (names.is_empty(), es()) {
            (false, false) => format!("Watching with {names}"),
            (false, true) => format!("Viendo con {names}"),
            (true, false) => "Nobody else is here yet".to_owned(),
            (true, true) => "Todavía no hay nadie más".to_owned(),
        }
    }
    pub fn unreachable() -> &'static str {
        if es() { "No se pudo conectar con el servicio de Ver juntos." } else { "Couldn't reach the Watch together service." }
    }
    pub fn not_here(title: &str) -> String {
        if es() { format!("{title} no está en tus servidores.") } else { format!("{title} isn't on your servers.") }
    }
}

#[cfg(test)]
#[path = "plx_room_tests.rs"]
mod tests;
