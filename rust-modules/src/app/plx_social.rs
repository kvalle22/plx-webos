//! PlxTizen fork: reads plex.tv's social side for the pages (plx-tizen `src/main.ts` `activityFor`, `showMe`; `servers.ts` `listEditions`).
//! Every request runs on a thread of its own and lands here; [`Social::view`] is what the pages draw.
use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use plx_appkit::plx_social::{Edition, Me, Mine, Mirror, SocialReq, SocialView, TitleSocial};
use plx_data::pms::{PmsMovie, KIND_MOVIE, KIND_SHOW};
use plx_plex::plex::account::AccountClient;
use plx_plex::plex::community::{Activity, Entry, Profile};
use plx_plex::plex::{GuidKind, ServerId};

/// Title pages kept: a way back through a few of them asks nothing again.
const TITLES: usize = 12;
/// A screen's width of the wide cards and a little more: the history is read on until it has them.
const FULL: usize = 8;
const PAGES: usize = 4;

/// Whose answers these are, and with what they are asked.
#[derive(Clone, Default)]
pub(crate) struct Asker {
    pub uid: String,
    pub name: String,
    pub thumb: String,
    /// The app's id at plex.tv, and the profile's token there.
    pub account: Option<(String, String)>,
    pub sid: ServerId,
    pub activity: bool,
}

enum Got {
    Activity(ServerId, String, Vec<Activity>),
    Editions(ServerId, String, Vec<Edition>),
    Profile(Option<Profile>),
    History(Option<(Vec<Mine>, Option<String>)>),
    Ratings(Vec<Mine>),
    Reviews(Vec<Mine>),
    Watchlist(Vec<Mine>),
    Friends(usize),
}

/// Answers on their way in.
pub(crate) struct Mail(Vec<(u32, Got)>);
impl Mail { pub(crate) fn is_empty(&self) -> bool { self.0.is_empty() } }

pub(crate) struct Social {
    line: (Sender<(u32, Got)>, Receiver<(u32, Got)>),
    /// Moves with the profile and with every opening of its page: an older answer is dropped.
    epoch: u32,
    uid: String,
    view: SocialView,
    asked: Vec<(ServerId, String)>,
    me: Me,
    id: String,
    next: Option<String>,
    reading: bool,
    pages: usize,
    rated: (Vec<Mine>, Vec<Mine>),
}

impl Default for Social {
    fn default() -> Self {
        Social { line: channel(), epoch: 0, uid: String::new(), view: SocialView::default(), asked: Vec::new(), me: Me::default(), id: String::new(), next: None,
            reading: false, pages: 0, rated: Default::default() }
    }
}

impl Social {
    pub(crate) fn view(&self) -> &SocialView { &self.view }

    fn changed(&mut self) { self.view.revision = self.view.revision.wrapping_add(1) }

    pub(crate) fn ask(&mut self, req: SocialReq, who: Asker) {
        if who.uid != self.uid {
            // another profile: nothing of the last one's stays
            *self = Social { uid: who.uid.clone(), epoch: self.epoch.wrapping_add(1), view: SocialView { revision: self.view.revision.wrapping_add(1), ..SocialView::default() }, ..Social::default() };
        }
        match req {
            SocialReq::Title { sid, rk, guid, movie } => self.title(sid, rk, guid, movie, who),
            SocialReq::Show { sid, rk, title } => { (self.view.shown, self.view.shown_title) = (Some((sid, rk)), title); self.changed() }
            SocialReq::Me => self.open(who),
            SocialReq::MoreHistory => self.read_on(who),
        }
    }

    fn title(&mut self, sid: ServerId, rk: String, guid: String, movie: bool, who: Asker) {
        if self.asked.contains(&(sid, rk.clone())) { return }
        self.asked.push((sid, rk.clone()));
        if self.asked.len() > TITLES {
            let (sid, rk) = self.asked.remove(0);
            self.view.titles.retain(|t| (t.sid, &t.rk) != (sid, &rk));
        }
        if let (true, Some(hex), Some(account)) = (who.activity, hex_of(&guid), who.account) {
            let (rk, hex) = (rk.clone(), hex.to_owned());
            self.work("plx-activity", move || Some(Got::Activity(sid, rk, client(&account).title_activity(&hex)?)));
        }
        if movie && guid.starts_with("plex://movie/") {
            self.work("plx-editions", move || {
                let found = plx_plex::plex::client_for(sid)?.find_by_guid(&guid)?.metadata;
                let library = found.iter().find(|m| m.rating_key == rk)?.library_section_id;
                let editions = found.iter().filter(|m| m.library_section_id == library).map(|m| Edition {
                    rk: m.rating_key.clone(), name: m.edition_title.clone(), dur_ms: m.duration,
                    resolution: m.media.first().map(|v| v.video_resolution.clone()).unwrap_or_default(),
                }).collect::<Vec<_>>();
                (editions.len() > 1).then_some(Got::Editions(sid, rk, editions))
            });
        }
    }

    fn open(&mut self, who: Asker) {
        self.epoch = self.epoch.wrapping_add(1);
        (self.next, self.pages, self.reading, self.rated) = (None, 0, false, Default::default());
        self.me = Me { name: who.name.clone(), thumb: who.thumb.clone(), ..Me::default() };
        // what was read before stays up while it is read again
        if self.view.me().is_none() { self.view.me = Mirror::Asking }
        self.changed();
        let Some(account) = who.account else { self.view.me = Mirror::Failed; return };
        self.work("plx-me", move || Some(Got::Profile(client(&account).profile())));
    }

    /// The rest of the page, once the profile's id is known.
    fn opened(&mut self, profile: Profile, who: Asker) {
        (self.id, self.me.plan, self.me.joined) = (profile.uuid, profile.plan, profile.joined);
        let Some(account) = who.account.clone() else { return };
        let (id, sid) = (self.id.clone(), who.sid);
        self.read_on(who);
        let (a, i) = (account.clone(), id.clone());
        self.work("plx-ratings", move || Some(Got::Ratings(cards(client(&a).ratings(&i)?, sid))));
        let a = account.clone();
        self.work("plx-reviews", move || Some(Got::Reviews(cards(client(&a).reviews(&id)?, sid))));
        let a = account.clone();
        self.work("plx-friends", move || Some(Got::Friends(client(&a).friends()?.len())));
        self.work("plx-list", move || {
            let client = client(&account);
            let page = client.watchlist_page(0, 30, None, &mut client.watchlist_transport()).ok()?;
            Some(Got::Watchlist(cards(page.items.into_iter().map(|w| Entry { show: w.guid.starts_with("plex://show/"), title: w.title.unwrap_or_default(),
                year: w.year.map_or(0, i64::from), poster: w.thumb.unwrap_or_default(), guid: w.guid, ..Entry::default() }).collect(), sid)))
        });
    }

    fn read_on(&mut self, who: Asker) {
        let more = self.pages == 0 || self.next.is_some();
        let Some(account) = who.account.filter(|_| more && !self.reading && !self.id.is_empty()) else { return };
        self.reading = true;
        let (id, after, sid) = (self.id.clone(), self.next.clone(), who.sid);
        self.work("plx-history", move || Some(Got::History(client(&account).watch_history(&id, after.as_deref()).map(|(entries, next)| (cards(entries, sid), next)))));
    }

    fn work(&self, name: &'static str, job: impl FnOnce() -> Option<Got> + Send + 'static) {
        let (line, epoch) = (self.line.0.clone(), self.epoch);
        plx_base::task::spawn_off_frame(name, move |_off| {
            if let Some(got) = job() { let _ = line.send((epoch, got)); }
            plx_machine::present::wake_from_worker();
        });
    }

    /// What has landed since the last frame.
    pub(crate) fn mail(&self) -> Mail { Mail(self.line.1.try_iter().collect()) }

    pub(crate) fn land(&mut self, mail: Mail, who: &Asker) {
        for (epoch, got) in mail.0 {
            // a title's answers are of the profile, not of one opening of its page
            if epoch != self.epoch && !matches!(got, Got::Activity(..) | Got::Editions(..)) { continue }
            self.take(got, who);
        }
    }

    fn title_mut(&mut self, sid: ServerId, rk: &str) -> Option<&mut TitleSocial> {
        if !self.asked.iter().any(|(s, r)| (*s, r.as_str()) == (sid, rk)) { return None }
        let at = self.view.titles.iter().position(|t| (t.sid, t.rk.as_str()) == (sid, rk)).unwrap_or_else(|| {
            self.view.titles.push(Arc::new(TitleSocial { sid, rk: rk.to_owned(), activity: Vec::new(), editions: Vec::new() }));
            self.view.titles.len() - 1
        });
        Some(Arc::make_mut(&mut self.view.titles[at]))
    }

    fn take(&mut self, got: Got, who: &Asker) {
        match got {
            Got::Activity(sid, rk, activity) => { if let Some(t) = self.title_mut(sid, &rk) { t.activity = activity } }
            Got::Editions(sid, rk, editions) => { if let Some(t) = self.title_mut(sid, &rk) { t.editions = editions } }
            Got::Profile(None) => { if self.view.me().is_none() { self.view.me = Mirror::Failed } }
            Got::Profile(Some(profile)) => return self.opened(profile, who.clone()),
            Got::History(None) => {
                self.reading = false;
                self.next = None;
                self.me.more = false;
                self.pages = self.pages.max(1);
                self.publish();
            }
            Got::History(Some((page, next))) => {
                self.reading = false;
                self.pages += 1;
                one_each(&mut self.me.history, page);
                self.me.more = next.is_some();
                self.next = next;
                // an evening of one show's episodes is one card: a page can hold only a few
                if self.me.history.len() < FULL && self.pages < PAGES { self.read_on(who.clone()) }
                self.publish();
            }
            Got::Ratings(rated) => { self.rated.0 = rated; self.rate() }
            Got::Reviews(reviews) => { self.me.reviews = reviews.len(); self.rated.1 = reviews; self.rate() }
            Got::Watchlist(list) => { self.me.watchlist = list; self.publish() }
            Got::Friends(n) => { self.me.friends = n; self.publish() }
        }
        self.changed();
    }

    /// Ratings and reviews in one row, newest first: a review carries its stars, or the title's rating.
    fn rate(&mut self) {
        let (ratings, reviews) = &self.rated;
        let mut row = Vec::new();
        one_each(&mut row, reviews.iter().chain(ratings).cloned().collect());
        for card in &mut row {
            if card.stars == 0.0 { card.stars = ratings.iter().find(|r| r.item.rk == card.item.rk).map_or(0.0, |r| r.stars) }
        }
        row.sort_by(|a, b| b.date.cmp(&a.date));
        self.me.rated = row;
        self.publish();
    }

    /// Shown once there is a history to show, or there is none.
    fn publish(&mut self) {
        if self.pages > 0 { self.view.me = Mirror::Ready(Arc::new(self.me.clone())) }
    }
}

fn client(account: &(String, String)) -> AccountClient { AccountClient::new(&account.0, Some(&account.1)) }

/// The catalogue id at the end of a `plex://` guid; other agents' titles have none.
fn hex_of(guid: &str) -> Option<&str> { guid.strip_prefix("plex://").and_then(|g| g.split_once('/')).map(|(_, hex)| hex).filter(|h| !h.is_empty()) }

/// One card per title, the first one said.
fn one_each(row: &mut Vec<Mine>, more: Vec<Mine>) {
    let mut seen: BTreeSet<String> = row.iter().map(|m| m.item.rk.clone()).collect();
    row.extend(more.into_iter().filter(|m| seen.insert(m.item.rk.clone())));
}

/// The entries as cards: this server's own copy where it has one, else the catalogue's title.
fn cards(entries: Vec<Entry>, sid: ServerId) -> Vec<Mine> {
    let guids = |show: bool| -> Vec<String> { entries.iter().filter(|e| e.show == show).map(|e| e.guid.clone()).collect::<BTreeSet<_>>().into_iter().collect() };
    let mut own = std::collections::BTreeMap::new();
    if let Some(client) = plx_plex::plex::client_for(sid) {
        for (kind, guids) in [(GuidKind::Movie, guids(false)), (GuidKind::Show, guids(true))] {
            if guids.is_empty() { continue }
            for found in client.find_by_guids(kind, &guids).unwrap_or_default() { own.insert(found.guid, found.rating_key); }
        }
    }
    entries.into_iter().map(|e| Mine {
        item: PmsMovie {
            sid, rk: own.get(&e.guid).cloned().unwrap_or_else(|| e.guid.clone()), guid: hex_of(&e.guid).and_then(plx_data::watchlist::decode_hex),
            kind: if e.show { KIND_SHOW } else { KIND_MOVIE }, title: e.title, year: i32::try_from(e.year).unwrap_or(0), thumb: e.poster, art: e.art.clone(), ..PmsMovie::default()
        },
        wide: e.art, episode: e.episode, date: e.date, stars: e.stars, text: e.text, spoiler: e.spoiler,
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(rk: &str, date: &str, stars: f32, text: &str) -> Mine {
        Mine { item: PmsMovie { rk: rk.into(), ..PmsMovie::default() }, date: date.into(), stars, text: text.into(), ..Mine::default() }
    }
    fn nobody() -> Asker { Asker { uid: "me".into(), ..Asker::default() } }
    fn rks(row: &[Mine]) -> Vec<&str> { row.iter().map(|m| m.item.rk.as_str()).collect() }

    #[test]
    fn a_history_is_one_card_a_title_and_a_row_of_ratings_has_the_reviews() {
        let mut social = Social::default();
        social.take(Got::Ratings(vec![card("a", "2026-01-02", 4.0, ""), card("b", "2026-01-05", 3.0, "")]), &nobody());
        social.take(Got::Reviews(vec![card("a", "2026-01-09", 0.0, "Great")]), &nobody());
        assert!(social.view().me().is_none(), "not before the history");
        social.take(Got::History(Some((vec![card("x", "3", 0.0, ""), card("x", "2", 0.0, ""), card("y", "1", 0.0, "")], None))), &nobody());
        social.take(Got::History(Some((vec![card("y", "0", 0.0, ""), card("z", "0", 0.0, "")], None))), &nobody());
        let me = social.view().me().expect("ready").clone();
        assert_eq!(rks(&me.history), ["x", "y", "z"]);
        assert_eq!((me.history[0].date.as_str(), me.more, me.reviews), ("3", false, 1));
        assert_eq!(rks(&me.rated), ["a", "b"]);
        assert_eq!((me.rated[0].stars, me.rated[0].text.as_str()), (4.0, "Great"), "the review wears the rating");
    }

    #[test]
    fn another_profile_starts_over_and_only_asked_titles_land() {
        let sid = ServerId::UNSET;
        let mut social = Social::default();
        social.ask(SocialReq::Title { sid, rk: "1".into(), guid: String::new(), movie: true }, nobody());
        social.take(Got::Editions(sid, "1".into(), Vec::new()), &nobody());
        social.take(Got::Editions(sid, "2".into(), Vec::new()), &nobody());
        assert_eq!((social.view().title(sid, "1").is_some(), social.view().title(sid, "2").is_some()), (true, false));
        social.ask(SocialReq::Show { sid, rk: "1".into(), title: "Heat".into() }, Asker { uid: "other".into(), ..Asker::default() });
        assert!(social.view().shown().is_none());
    }

    #[test]
    fn a_guid_ends_in_its_catalogue_id() {
        assert_eq!((hex_of("plex://movie/5d7768"), hex_of("local://3"), hex_of("plex://movie/")), (Some("5d7768"), None, None));
    }
}
