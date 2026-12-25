//! PlxTizen fork: **the rooms that wait for a profile** (plx-tizen `src/main.ts` `startInvitePolling`, `inviteList`,
//! `sessionItem`): invites and rooms it was in, read from the relay every few seconds, as notes, Home's first row and the list of
//! the Watch together page; and who can be invited to a room of ours.
use super::plx_together::Me;
use plx_appkit::watch_party::{Friend, PartyView, Session, Tiles};
use plx_data::pms::PmsMovie;
use plx_ui::plx_look::social::{words, RELAY};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

const POLL_MS: u32 = 5_000;

/// Whose inbox it is, and the account their friends are read with.
#[derive(Default)]
pub(crate) struct Who {
    pub me: Me,
    /// The other profiles of the Plex Home.
    pub home: Vec<Friend>,
    pub account: Option<(String, String)>,
}

enum Got { Inbox(Option<String>), Friends(Vec<Friend>), Invited(String, bool) }

pub(crate) struct Inbox {
    line: (Sender<(String, Got)>, Receiver<(String, Got)>),
    uid: String,
    /// When it was last read; never: at once.
    asked: Option<u32>,
    /// Read once: what waited before the app opened is on Home, and says nothing.
    read: bool,
    sessions: Vec<Session>,
    noted: BTreeSet<String>,
    tiles: Tiles,
    revision: u32,
    friends: Option<Vec<Friend>>,
    wants_friends: bool,
}

impl Default for Inbox {
    fn default() -> Inbox {
        Inbox { line: channel(), uid: String::new(), asked: None, read: false, sessions: Vec::new(), noted: BTreeSet::new(), tiles: Tiles::default(),
            revision: 0, friends: None, wants_friends: false }
    }
}

fn http() -> String { RELAY.replacen("wss:", "https:", 1) }
fn plain(uid: &str) -> bool { !uid.is_empty() && uid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') }

/// The relay's `GET /inbox/<uid>`.
fn read(body: &str) -> Option<Vec<Session>> {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    let list = serde_json::from_str::<Value>(body).ok()?;
    Some(list.as_array()?.iter().map(|x| {
        let from = x.get("invitedBy").filter(|f| f.is_object());
        Session {
            code: text(x, "code"), title: text(x, "title"), thumb: text(x, "thumb"),
            viewers: x.get("viewers").and_then(Value::as_array).map_or(0, Vec::len),
            invited_by: from.map(|f| (text(f, "name"), text(f, "thumb"))),
        }
    }).filter(|s| s.code.len() == 6 && s.code.bytes().all(|b| b.is_ascii_digit())).collect())
}

impl Inbox {
    pub(crate) fn due(&self, now: u32) -> bool { self.asked.is_none_or(|at| now.wrapping_sub(at) >= POLL_MS) }

    /// `who`: given when it is [`Self::due`].
    pub(crate) fn pump(&mut self, now: u32, who: Option<Who>) {
        while let Ok((uid, got)) = self.line.1.try_recv() {
            if uid == self.uid { self.take(got) }
        }
        let Some(who) = who else { return };
        self.asked = Some(now);
        if who.me.uid != self.uid {
            // another profile: nothing of the last one's stays (a room it just made still wants its friends)
            let wants = self.wants_friends;
            *self = Inbox { uid: who.me.uid.clone(), asked: self.asked, revision: self.revision.wrapping_add(1), wants_friends: wants, ..Inbox::default() };
        }
        if !plain(&self.uid) { return }
        let url = format!("{}/inbox/{}", http(), self.uid);
        self.work("plx-inbox", move || Got::Inbox(plx_net::net::strict_get(&url).ok()));
        if std::mem::take(&mut self.wants_friends) {
            let Who { home, account, me } = who;
            self.work("plx-friends", move || {
                let friends = account.and_then(|(client, token)| plx_plex::plex::account::AccountClient::new(&client, Some(&token)).friends());
                plx_base::eventlog::log(&format!("together: {} friends, {} home profiles", friends.as_ref().map_or(-1, |f| f.len() as i64), home.len()));
                let mut all = home;
                all.extend(friends.unwrap_or_default().into_iter().map(|f| Friend { uid: f.uuid, name: f.name, thumb: f.thumb, home: false, invited: false }));
                let mut seen = BTreeSet::from([me.uid]);
                all.retain(|f| plain(&f.uid) && seen.insert(f.uid.clone()));
                Got::Friends(all)
            });
        }
    }

    fn work(&self, name: &'static str, job: impl FnOnce() -> Got + Send + 'static) {
        let (line, uid) = (self.line.0.clone(), self.uid.clone());
        plx_base::task::spawn_off_frame(name, move |_off| {
            let _ = line.send((uid, job()));
            plx_machine::present::wake_from_worker();
        });
    }

    fn take(&mut self, got: Got) {
        match got {
            Got::Inbox(body) => {
                let Some(sessions) = body.as_deref().and_then(read) else { return };
                for s in &sessions {
                    let Some((name, thumb)) = &s.invited_by else { continue };
                    if self.noted.insert(s.code.clone()) && self.read {
                        plx_base::eventlog::log("together: a new invite");
                        let picture = Some(thumb).filter(|t| !t.is_empty()).map(|t| (plx_plex::plex::current_server().raw(), t.clone()));
                        plx_ui::plx_notes::show(words::invited_to(name, &s.title), Some(name), picture);
                    }
                }
                self.read = true;
                if sessions == self.sessions { return }
                self.tiles = Tiles(Arc::new(sessions.iter().map(|s| Arc::new(tile(s))).collect()));
                self.revision = self.revision.wrapping_add(1);
                self.sessions = sessions;
            }
            Got::Friends(list) => self.friends = Some(list),
            Got::Invited(uid, done) => {
                if done { return }
                if let Some(f) = self.friends.iter_mut().flatten().find(|f| f.uid == uid) { f.invited = false }
                plx_ui::plx_notes::show(words::unreachable(), None, None);
            }
        }
    }

    /// A room of ours has invited nobody yet, and may want to.
    pub(crate) fn new_room(&mut self) {
        for f in self.friends.iter_mut().flatten() { f.invited = false }
        if self.friends.is_none() { (self.wants_friends, self.asked) = (true, None) }
    }

    pub(crate) fn invite(&mut self, uid: &str, code: &str, me: &Me) {
        let Some(friend) = self.friends.iter_mut().flatten().find(|f| f.uid == uid && !f.invited) else { return };
        friend.invited = true;
        let body = json!({ "to": [uid], "code": code, "from": { "name": me.name, "thumb": me.thumb } }).to_string();
        let (url, uid) = (format!("{}/invite", http()), uid.to_owned());
        self.work("plx-invite", move || {
            let sent = plx_net::net::request_evidence(&url, &["Content-Type: application/json".to_owned()], "POST", Some(body.as_bytes()), plx_net::net::API, false, Some(4096), None);
            Got::Invited(uid, sent.is_ok_and(|r| (200..300).contains(&r.status)))
        });
    }

    pub(crate) fn show(&self, view: &mut PartyView) {
        view.sessions = self.sessions.clone();
        view.friends = self.friends.clone();
        (view.tiles, view.tiles_revision) = (self.tiles.clone(), self.revision);
    }
}

/// Home's card of a room: its poster, and why it is there.
fn tile(s: &Session) -> PmsMovie {
    PmsMovie {
        sid: plx_plex::plex::current_server(), rk: format!("{}{}", plx_appkit::watch_party::ROOM_KEY, s.code), title: s.title.clone(), thumb: s.thumb.clone(),
        summary: plx_appkit::watch_party::why_listed(s), ..PmsMovie::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"[{"code":"123456","title":"Heat","ratingKey":"9","thumb":"/t/9","viewers":["Ana","Leo"],"at":1,"invitedBy":{"name":"Ana","thumb":"https://p/a"}},
        {"code":"654321","title":"Alien","thumb":"","viewers":[],"at":1},{"code":"nope"}]"#;

    #[test]
    fn an_inbox_is_read_and_becomes_cards() {
        let list = read(LIST).expect("a list");
        assert_eq!(list.len(), 2, "a code that isn't one is left out");
        assert_eq!((list[0].viewers, list[0].invited_by.as_ref().map(|f| f.0.as_str())), (2, Some("Ana")));
        assert_eq!(list[1].invited_by, None);
        let mut inbox = Inbox { uid: "me".into(), ..Inbox::default() };
        inbox.take(Got::Inbox(Some(LIST.into())));
        let mut view = PartyView::default();
        inbox.show(&mut view);
        assert_eq!((view.tiles.0.len(), view.tiles.0[0].rk.as_str(), view.tiles_revision), (2, "together:123456", 1));
        assert_eq!((view.tiles.0[0].summary.as_str(), view.tiles.0[1].summary.as_str()), ("Ana invited you", "Rejoin"));
        inbox.take(Got::Inbox(Some(LIST.into())));
        inbox.take(Got::Inbox(None));
        assert_eq!((inbox.revision, inbox.sessions.len()), (1, 2), "the same list again, or none read, changes nothing");
    }

    #[test]
    fn a_friend_is_invited_once_a_room() {
        let friend = Friend { uid: "f1".into(), name: "Ana".into(), thumb: String::new(), home: false, invited: true };
        let mut inbox = Inbox { friends: Some(vec![friend]), ..Inbox::default() };
        inbox.take(Got::Invited("f1".into(), true));
        assert!(inbox.friends.as_ref().unwrap()[0].invited);
        inbox.new_room();
        assert!(!inbox.friends.as_ref().unwrap()[0].invited);
    }
}
