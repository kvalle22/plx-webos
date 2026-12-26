//! PlxTizen fork: **Watch together through our relay** (plx-tizen `src/together.ts`, `main.ts` `followRoom`): the connection, our
//! own copy of the room's title, and the player, around the rules of [`super::plx_room`]. It stands behind Płyń's `WatchParty`
//! driver, so the player's keys, the pages and the title's opening go through the same doors.
use super::adapters::watch_party::{Arrival, WatchPartyAdapter};
use super::plx_room::{words, Out, Press, Room, Seen, State};
use super::watch_party::Launch;
use super::watch_party_follow::FollowEffect;
use super::watch_party_media as copies;
use super::watch_party_player::{PlayerPort, PlayingFile};
use plx_appkit::watch_party::{Asked, Failure, Here, Load, PartyView, RoomLook, Person, Phase, Refusal, RoomMedia, Status};
use plx_owp::party::{NetEvent, PlayerAction};
use serde_json::json;

use plx_ui::plx_look::social::RELAY;
const RETRY_MS: i64 = 2_000;
const RETRIES: u32 = 5;
const CONNECT_MS: i64 = 10_000;
/// Loaded for the host's lobby: said again this often, for whoever joined since.
const READY_MS: i64 = 3_000;
/// This close to the end, a player that closed had finished.
const END_MS: i64 = 5_000;

/// Who we are in the room: the profile's name and picture, and the Plex id its inbox is under.
#[derive(Debug, Clone, Default)]
pub(crate) struct Me {
    pub name: String,
    pub thumb: String,
    pub uid: String,
    /// The server that fetches people's pictures.
    pub sid: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link { Connecting, In, Lost }

#[derive(Debug, Clone, PartialEq)]
enum Copy { None, Looking, Found { machine: String, rating_key: String, version: i64 }, Missing }

/// How a visit to a room ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum End { Left, Failed(Refusal) }

pub(crate) struct Together {
    room: Room,
    me: Me,
    code: String,
    generation: u64,
    conn: u64,
    link: Link,
    retries: u32,
    /// When to give up connecting, or to try again.
    due: i64,
    /// The title `copy` is about.
    title: Option<State>,
    copy: Copy,
    search: u64,
    opened: bool,
    attached: bool,
    started: bool,
    /// The host is in its lobby: our player loads the title behind ours and holds it. `held`: it is loaded.
    parked: bool,
    held: bool,
    /// ...or it could not be opened.
    broken: bool,
    /// The wait is over: play is asked for until the player takes it.
    going: bool,
    /// Sent to where the room is once, before it counts as started.
    aligned: bool,
    /// Where our player was last seen, and how long the title is.
    at: (i64, i64),
    /// Played to its end: the next title is waited for.
    finished: Option<State>,
    ready_at: i64,
    /// We made this room, for a title that starts here (ms).
    hosting: Option<i64>,
    /// Joined from a list or Home, not from the page that asks for a code: a room that is gone is said in a note.
    pub(crate) listed: bool,
    todo: Vec<Out>,
    following: Vec<FollowEffect>,
}

fn url_of(code: &str, me: &Me) -> String {
    let part = |text: &str| text.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => char::from(b).to_string(),
        _ => format!("%{b:02X}"),
    }).collect::<String>();
    format!("{RELAY}/room/{code}?name={}&thumb={}&uid={}", part(&me.name), part(&me.thumb), part(&me.uid))
}

impl Together {
    pub(crate) fn join(code: &str, me: Me, generation: u64, now: i64, adapter: &mut WatchPartyAdapter) -> Together {
        let ours = Together {
            room: Room::new(&me.name), me, code: code.to_owned(), generation, conn: 1, link: Link::Connecting, retries: 0, due: now + CONNECT_MS,
            title: None, copy: Copy::None, search: 0, opened: false, attached: false, started: false, parked: false, held: false, broken: false, going: false, aligned: false, at: (0, 0), finished: None, ready_at: 0,
            hosting: None, listed: false, todo: Vec::new(), following: Vec::new(),
        };
        adapter.open_kept((generation, 1), url_of(code, &ours.me));
        ours
    }

    /// A room of our own for `rating_key` on the server `machine`, from `resume_ms`: it waits in its lobby until [`Self::start`].
    pub(crate) fn host_of(machine: &str, rating_key: &str, resume_ms: i64, me: Me, generation: u64, now: i64, adapter: &mut WatchPartyAdapter) -> Together {
        let code = (100_000 + (adapter.draw() * 900_000.0) as u32).min(999_999).to_string();
        let mut ours = Self::join(&code, me, generation, now, adapter);
        ours.hosting = Some(resume_ms);
        ours.go_on(machine, rating_key, adapter);
        ours
    }

    /// The title we keep the time of: ours to play as it is, and its name to be looked up for the others.
    fn go_on(&mut self, machine: &str, rating_key: &str, adapter: &mut WatchPartyAdapter) {
        self.copy = Copy::Found { machine: machine.to_owned(), rating_key: rating_key.to_owned(), version: 0 };
        (self.started, self.aligned, self.at, self.room.unnamed) = (false, false, (0, 0), true);
        self.search += 1;
        adapter.name((self.generation, self.search), machine, rating_key);
    }

    fn named(&mut self, named: Option<(serde_json::Value, i64)>, now: i64) -> Option<End> {
        let Some((mut title, first)) = named else {
            log("the title we play has no name: nobody could follow it");
            plx_ui::plx_notes::show(plx_ui::plx_look::social::words::failed(), None, None);
            return Some(End::Failed(Refusal::Other));
        };
        if let Copy::Found { version, .. } = &mut self.copy { *version = first }
        let lobby = !self.opened && self.hosting.is_some();
        title["pos"] = json!(if lobby { self.hosting.unwrap_or(0) } else { self.at.0 });
        title["lobby"] = json!(lobby);
        self.room.name(title, now, &mut self.todo);
        self.title = self.room.last.clone();
        None
    }

    /// The host's Start: our player opens the title, and the others start with its first picture.
    pub(crate) fn start(&mut self) {
        if !self.lobby() || !matches!(self.copy, Copy::Found { .. }) { return }
        if self.parked {
            log(&format!("we start, {}", if self.held { "ours is loaded" } else { "ours still loads" }));
            (self.parked, self.held, self.going) = (false, false, true);
            self.following.push(FollowEffect::Show);
        } else if !self.opened {
            self.opened = true;
            self.following.push(FollowEffect::Open);
        }
    }

    /// Our own lobby: the title waits for our Start.
    fn lobby(&self) -> bool { self.room.host && self.in_room() && self.room.last.as_ref().is_some_and(|s| s.lobby) }

    /// A guest in the player: their previous and next are asked of the clock.
    pub(crate) fn asks(&self) -> bool { self.attached() && !self.room.host }
    pub(crate) fn ask(&mut self, prev: bool, pick: usize) { if self.asks() { self.room.ask(prev, pick, &mut self.todo) } }
    pub(crate) fn code(&self) -> &str { &self.code }

    pub(crate) fn close(&mut self, adapter: &mut WatchPartyAdapter) { adapter.close((self.generation, self.conn), 1000); }

    pub(crate) fn in_room(&self) -> bool { (self.link != Link::Connecting || self.conn > 1) && self.room.last.is_some() }
    pub(crate) fn host(&self) -> bool { self.room.host }
    pub(crate) fn attached(&self) -> bool { self.attached && self.in_room() }
    pub(crate) fn take_following(&mut self) -> Vec<FollowEffect> { std::mem::take(&mut self.following) }
    pub(crate) fn position_ns(&self, now: i64) -> Option<i64> { self.room.position(now).map(|ms| ms.max(0).saturating_mul(1_000_000)) }

    pub(crate) fn launch(&self, now: i64) -> Option<Launch> {
        let Copy::Found { machine, rating_key, version } = &self.copy else { return None };
        Some(Launch { machine: machine.clone(), rating_key: rating_key.clone(), version: *version, resume_ns: self.position_ns(now) })
    }

    /// The viewer's press. Answers whether the room does it: a play, a pause or a seek is only said here, the app does it.
    pub(crate) fn press(&mut self, press: super::watch_party::Press, now: i64) -> bool {
        use super::watch_party::Press as Theirs;
        let seen = Seen { pos: self.at.0, started: self.started, ..Seen::default() };
        let press = match press {
            Theirs::Rate { permille } => {
                self.room.pick_rate(f64::from(permille) / 1000.0, &mut self.todo);
                return true;
            }
            Theirs::Play => Press::Play,
            Theirs::Pause => Press::Pause,
            Theirs::Seek { position_ns } => Press::Seek(position_ns.max(0) / 1_000_000),
        };
        self.room.press(press, seen, now, &mut self.todo);
        false
    }

    /// Look for our copy again (it wasn't there).
    pub(crate) fn search_again(&mut self, adapter: &mut WatchPartyAdapter) {
        self.title = None;
        self.look(adapter);
    }

    pub(crate) fn pump(&mut self, now: i64, adapter: &mut WatchPartyAdapter, player: &mut impl PlayerPort) -> Option<End> {
        let file = player.file();
        let seen = file.as_ref().is_some_and(|f| self.is_ours(f)).then(|| player.observe());
        let landed = seen.as_ref().is_some_and(|o| o.progress.settled);
        let seen = seen.map(|o| o.reads);
        if self.parked && self.room.last.as_ref().is_some_and(|s| !s.lobby) {
            log(&format!("the host started, {}", if self.held { "ours is loaded" } else { "ours still loads" }));
            (self.parked, self.held, self.going) = (false, false, true);
        }
        if let Some(reads) = seen.as_ref().filter(|_| self.going) {
            self.going = reads.paused;
            if reads.paused { let _ = player.run(PlayerAction::Play); }
        }
        if let Some(reads) = &seen {
            self.attached = true;
            self.at = (reads.position_ms, reads.duration_ms.unwrap_or(self.at.1));
            if self.parked {
                let broken = player.failed();
                if std::mem::replace(&mut self.broken, broken) != broken { self.ready_at = now }
                // asked until it is taken: a player that is only starting may not take it yet
                if !reads.paused && !broken { let _ = player.run(PlayerAction::Pause); }
                if reads.paused && !reads.buffering && !broken && !std::mem::replace(&mut self.held, true) {
                    log(&format!("loaded at {} ms, waiting for the host", reads.position_ms));
                    self.ready_at = now;
                }
            }
            let shown = reads.first_frame_shown && landed && !self.started && !self.parked && !self.going; // held still: not a pause of ours to tell the room
            let start = if shown && !self.aligned { self.room.start_at(reads.position_ms, now) } else { None };
            self.aligned |= shown;
            if let Some(position_ms) = start.filter(|_| !reads.paused) {
                log(&format!("the title opened at {} ms: to {position_ms}", reads.position_ms));
                if let Err(error) = player.run(PlayerAction::Seek { position_ms }) { log(&format!("refused: {error:?}")) }
            } else if shown {
                self.started = true;
                self.room.opened(now);
                if self.room.rate != 1.0 { self.todo.push(Out::Rate(self.room.rate)) }
                self.todo.push(Out::Note(None, words::watching_with(&self.room.peers)));
            }
        } else if self.attached && (!player.in_player() || file.is_some()) {
            // the player closed, or went on to a title that isn't the room's
            self.attached = false;
            let ended = self.at.1 > 0 && self.at.0 >= self.at.1 - END_MS;
            match &file {
                Some(next) if self.room.host => {
                    log("we went on to another title: the room comes along");
                    self.go_on(&next.machine, &next.rating_key, adapter);
                }
                None if ended && !self.room.host => {
                    self.finished = self.title.take();
                    self.copy = Copy::None;
                }
                _ => return Some(End::Left),
            }
        }
        let seen = seen.map(|r| Seen { pos: r.position_ms, paused: r.paused, buffering: r.buffering, started: self.started, landed });

        while let Some(arrival) = adapter.poll() {
            match arrival {
                Arrival::Net { key, event } if key == (self.generation, self.conn) => {
                    if let Some(end) = self.heard(event, seen, now) { return Some(end) }
                }
                Arrival::Resolved { key, resolution } if key == (self.generation, self.search) => self.found(resolution),
                Arrival::Named { key, named } if key == (self.generation, self.search) => {
                    if let Some(end) = self.named(named, now) { return Some(end) }
                }
                Arrival::Named { .. } | Arrival::Net { .. } | Arrival::Resolved { .. } | Arrival::Got { .. } | Arrival::Probed { .. } | Arrival::Described { .. } => {}
            }
        }
        match self.link {
            Link::Connecting if now >= self.due => return Some(self.unreachable()),
            Link::Lost if now >= self.due => {
                self.conn += 1;
                (self.link, self.due) = (Link::Connecting, now + CONNECT_MS);
                adapter.open_kept((self.generation, self.conn), url_of(&self.code, &self.me));
            }
            Link::Connecting | Link::Lost | Link::In => {}
        }
        // our own lobby: the film loads behind it, for our Start
        if self.hosting.is_some() && self.lobby() && !self.opened && matches!(self.copy, Copy::Found { .. }) {
            (self.opened, self.parked) = (true, true);
            self.following.push(FollowEffect::Open);
        }
        self.room.step(seen, now, &mut self.todo);
        if now >= self.ready_at && self.in_lobby() {
            self.ready_at = now + READY_MS;
            self.say_ready();
        }
        self.act(adapter, player);
        None
    }

    fn is_ours(&self, file: &PlayingFile) -> bool {
        matches!(&self.copy, Copy::Found { machine, rating_key, .. } if *machine == file.machine && *rating_key == file.rating_key)
    }

    fn in_lobby(&self) -> bool { self.link == Link::In && !self.room.host && self.room.last.as_ref().is_some_and(|s| s.lobby) }

    fn unreachable(&mut self) -> End {
        plx_ui::plx_notes::show(words::unreachable(), None, None);
        End::Failed(Refusal::Unreachable)
    }

    fn heard(&mut self, event: NetEvent, seen: Option<Seen>, now: i64) -> Option<End> {
        match event {
            NetEvent::Opened => {}
            NetEvent::Text(text) => {
                use plx_shell_sdl::ui_sounds::{play, Sound};
                if text.contains(r#""type":"join""#) { play(Sound::Join) } else if text.contains(r#""type":"leave""#) { play(Sound::Leave) }
                self.room.receive(&text, seen, now, &mut self.todo);
                if self.link == Link::Connecting && text.contains("\"welcome\"") {
                    log(&format!("{} as {}, {} others", if self.retries > 0 { "back in the room" } else { "in the room" },
                        if self.room.host { "the clock" } else { "a guest" }, self.room.peers.len()));
                    (self.link, self.retries) = (Link::In, 0);
                    // someone else's room under the code we drew: not ours to take over
                    if self.hosting.is_some() && !self.room.host && self.conn == 1 { return Some(self.unreachable()) }
                    match &self.room.last {
                        // the relay kept nothing of what we said while it was away
                        Some(last) if self.lobby() => self.todo.push(Out::Send(last.word())),
                        None if self.hosting.is_none() => {
                            if self.listed { plx_ui::plx_notes::show(plx_ui::plx_look::social::words::no_session(), None, None) }
                            return Some(End::Failed(Refusal::NotFound));
                        }
                        _ => {}
                    }
                }
            }
            NetEvent::OpenFailed | NetEvent::Closed(_) => {
                self.retries += 1;
                log(&format!("the relay's connection ended ({event:?}), try {}", self.retries));
                if !self.in_room_before() || self.retries > RETRIES { return Some(self.unreachable()) }
                (self.link, self.due) = (Link::Lost, now + RETRY_MS);
            }
        }
        None
    }

    fn in_room_before(&self) -> bool { (self.link != Link::Connecting && self.room.last.is_some()) || self.conn > 1 }

    /// The room's title, against the one we have: find our copy of a new one, open it once the host has started.
    fn look(&mut self, adapter: &mut WatchPartyAdapter) {
        if self.hosting.is_some() && self.room.host { return } // it plays what we play
        let Some(last) = self.room.last.clone() else { return };
        if self.finished.as_ref().is_some_and(|done| done.same_title(&last)) { return }
        self.finished = None;
        if !self.title.as_ref().is_some_and(|title| title.same_title(&last)) {
            (self.opened, self.attached, self.started, self.aligned, self.held, self.at) = (false, false, false, false, false, (0, 0));
            self.copy = Copy::Looking;
            self.search += 1;
            adapter.resolve((self.generation, self.search), copies::plex_title(&last.rating_key, &last.guid, &last.title, last.season, last.episode));
            self.title = Some(last);
        }
        self.open_if_started();
    }

    fn found(&mut self, resolution: copies::Resolution) {
        let Some(title) = &self.title else { return };
        let found: Vec<_> = resolution.answer.unwrap_or_default();
        let parsed: Vec<(&str, &str, i64)> = found.iter().filter_map(|c| copies::parse_reference(&c.reference)).collect();
        // the host's own library first, when it is one of ours
        let chosen = parsed.iter().find(|(_, key, _)| *key == title.rating_key).or(parsed.first());
        self.copy = match chosen {
            Some((machine, key, version)) => Copy::Found { machine: (*machine).to_owned(), rating_key: (*key).to_owned(), version: *version },
            None => Copy::Missing,
        };
        log(&format!("{} of our copies fit the room's title", parsed.len()));
        if self.copy == Copy::Missing { plx_ui::plx_notes::show(words::not_here(&title.title), None, None) }
        self.ready_at = 0;
        self.open_if_started();
    }

    /// Our copy is opened as soon as it is found; while the host is in its lobby it is only loaded.
    fn open_if_started(&mut self) {
        let Some(lobby) = self.room.last.as_ref().map(|s| s.lobby) else { return };
        if !self.opened && matches!(self.copy, Copy::Found { .. }) {
            (self.opened, self.parked) = (true, lobby);
            self.following.push(FollowEffect::Open);
        }
    }

    /// Our player holds the title behind a lobby.
    pub(crate) fn parked(&self) -> bool { self.parked }
    /// ...a guest's, which is only drawn over the player ([`plx_ui::plx_look::social::cover`]); the host's page stays itself.
    pub(crate) fn covered(&self) -> bool { self.parked && !self.broken && !self.room.host }

    fn readiness(&self) -> (&'static str, i64) {
        match self.copy { Copy::Found { .. } if self.parked && self.broken => ("failed", 0), Copy::Found { .. } if self.parked && !self.held => ("buffering", 0), Copy::Found { .. } => ("ready", 100), Copy::Missing => ("failed", 0), Copy::Looking | Copy::None => ("buffering", 0) }
    }

    fn say_ready(&mut self) {
        let (status, pct) = self.readiness();
        self.todo.push(Out::Send(json!({ "type": "ready", "status": status, "pct": pct })));
    }

    fn act(&mut self, adapter: &mut WatchPartyAdapter, player: &mut impl PlayerPort) {
        // what one act asks for (a new title) is done in the next round
        while !self.todo.is_empty() {
            for out in std::mem::take(&mut self.todo) {
                let action = match out {
                    Out::Send(v) => { if self.link == Link::In { adapter.send((self.generation, self.conn), v.to_string()) } continue }
                    Out::Note(who, text) => {
                        let thumb = who.as_deref().and_then(|w| if w == self.me.name { Some(self.me.thumb.as_str()).filter(|t| !t.is_empty()) } else { self.room.thumb_of(w) });
                        plx_ui::plx_notes::show(text, who.as_deref(), thumb.map(|t| (self.me.sid, t.to_owned())));
                        continue
                    }
                    Out::Title => { self.look(adapter); continue }
                    Out::Go { prev, pick } => { if self.attached { self.following.push(FollowEffect::Go { prev, pick }) } continue }
                    Out::Play => PlayerAction::Play,
                    Out::Pause => PlayerAction::Pause,
                    Out::Seek(position_ms) => PlayerAction::Seek { position_ms },
                    Out::Rate(rate) => PlayerAction::SetRate { rate },
                };
                if !self.attached { continue }
                if let Err(error) = player.run(action) { log(&format!("{action:?} refused: {error:?}")) }
            }
        }
    }

    fn look_of(&self, lobby: bool) -> RoomLook {
        let Some(last) = &self.room.last else { return RoomLook::default() };
        let load = |(status, pct): (&str, i64)| match status { "ready" => Load::Ready, "failed" => Load::Failed, _ => Load::Buffering(pct) };
        let ours = match &self.copy { Copy::Found { machine, .. } => plx_plex::plex::id_of_machine(machine), _ => None };
        RoomLook {
            sid: ours.map_or(self.me.sid, |sid| sid.raw()),
            poster: last.picture("thumb"),
            art: last.picture("art"),
            people: std::iter::once((self.me.thumb.clone(), lobby.then(|| load(self.readiness()))))
                .chain(self.room.peers.iter().map(|p| (p.thumb.clone(), self.room.loading.get(&p.name).filter(|_| lobby).map(|(s, pct)| load((s, *pct)))))).collect(),
        }
    }

    pub(crate) fn view(&self) -> PartyView {
        let in_room = self.in_room();
        let lobby = self.room.last.as_ref().is_some_and(|s| s.lobby);
        let person = |name: &str, you: bool, host: bool| Person {
            peer: name.to_owned(), name: name.to_owned(), you, host,
            status: match if you { Some(self.readiness().0) } else { self.room.loading.get(name).map(|(status, _)| status.as_str()) }.filter(|_| lobby && !host) {
                Some("ready") => Some(Status::Playing),
                Some("failed") => Some(Status::NotWatching),
                Some(_) => Some(Status::Choosing),
                None => None,
            },
        };
        PartyView {
            phase: match self.link { Link::Connecting if !in_room => Phase::Connecting, Link::In => Phase::Room, Link::Connecting | Link::Lost => Phase::Reconnecting },
            code: if in_room { format!("{} {}", &self.code[..3], &self.code[3..]) } else { String::new() },
            can_control: true,
            people: std::iter::once(person(&self.me.name, true, self.room.host)).chain(self.room.peers.iter().map(|p| person(&p.name, false, p.host))).collect(),
            media: self.room.last.as_ref().map(|s| RoomMedia { title: s.title.clone(), year: None, episode: None, duration_ms: None }),
            here: match self.copy {
                Copy::Missing => Here::NoCopy,
                _ if self.parked => Here::NoMedia,
                Copy::Found { .. } if self.attached => Here::Watching,
                Copy::Found { .. } if self.opened => Here::Away,
                Copy::Found { .. } | Copy::None => Here::NoMedia, // waiting for the host
                Copy::Looking => Here::Looking,
            },
            attached: self.attached,
            // a room being made is laid out as the lobby it becomes: nothing moves when its code comes
            lobby: (self.lobby() || (self.hosting.is_some() && !in_room && !self.opened)) && (!self.attached || self.parked),
            look: self.look_of(lobby),
            ..PartyView::default()
        }
    }
}

pub(crate) fn failure(refusal: Refusal) -> Failure { Failure { asked: Asked::Join, refusal } }

fn log(what: &str) { plx_base::eventlog::log(&format!("together: {what}")); }

#[cfg(test)]
#[path = "plx_together_tests.rs"]
mod tests;
