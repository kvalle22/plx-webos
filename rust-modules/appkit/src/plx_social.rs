//! PlxTizen fork: what the app has read of plex.tv's social side for its pages (`src/app/plx_social.rs` reads it): what you and your friends
//! did with a title, a film's other editions, and the profile's own page. It travels with [`crate::watch_party::PartyView`].
use std::sync::Arc;

use plx_data::pms::PmsMovie;
use plx_plex::plex::community::Activity;
use plx_plex::plex::ServerId;

/// What a page asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocialReq {
    /// A title page has its item.
    Title { sid: ServerId, rk: String, guid: String, movie: bool },
    /// The list pages are about this title from now on.
    Show { sid: ServerId, rk: String, title: String },
    /// The profile's page is up.
    Me,
    /// …and its watch history nears its end.
    MoreHistory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edition {
    pub rk: String,
    /// Empty: the plain cut.
    pub name: String,
    pub dur_ms: i64,
    /// `4k`, `1080`.
    pub resolution: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TitleSocial {
    pub sid: ServerId,
    pub rk: String,
    pub activity: Vec<Activity>,
    /// This film's editions, itself among them; empty when it has no other.
    pub editions: Vec<Edition>,
}

/// A card of the profile's page, and what is written of it.
#[derive(Clone, Default)]
pub struct Mine {
    pub item: PmsMovie,
    pub wide: String,
    pub episode: Option<(i64, i64, String)>,
    pub date: String,
    pub stars: f32,
    pub text: String,
    pub spoiler: bool,
}

#[derive(Clone, Default)]
pub struct Me {
    pub name: String,
    pub thumb: String,
    /// The Plex Pass plan, while there is one.
    pub plan: Option<String>,
    pub joined: i64,
    pub friends: usize,
    pub reviews: usize,
    pub history: Vec<Mine>,
    pub more: bool,
    pub rated: Vec<Mine>,
    pub watchlist: Vec<Mine>,
}

#[derive(Clone, Default)]
pub enum Mirror {
    #[default]
    Asking,
    Failed,
    Ready(Arc<Me>),
}

#[derive(Clone, Default)]
pub struct SocialView {
    /// Moves with every answer.
    pub revision: u32,
    pub titles: Vec<Arc<TitleSocial>>,
    pub shown: Option<(ServerId, String)>,
    pub shown_title: String,
    pub me: Mirror,
}

impl SocialView {
    pub fn title(&self, sid: ServerId, rk: &str) -> Option<&TitleSocial> {
        self.titles.iter().find(|t| t.sid == sid && t.rk == rk).map(|t| &**t)
    }
    pub fn shown(&self) -> Option<&TitleSocial> { self.shown.as_ref().and_then(|(sid, rk)| self.title(*sid, rk)) }
    pub fn me(&self) -> Option<&Arc<Me>> { if let Mirror::Ready(me) = &self.me { Some(me) } else { None } }
}

/// The day of an ISO 8601 time (UTC) where the television stands.
pub fn local_day(iso: &str) -> Option<[i32; 3]> {
    let n = |a: usize, b: usize| iso.get(a..b)?.parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let clock = n(11, 13).unwrap_or(0) * 3600 + n(14, 16).unwrap_or(0) * 60 + n(17, 19).unwrap_or(0);
    // days since 1970 of a Gregorian date (Howard Hinnant's days_from_civil)
    let (y, shift) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * shift + 2) / 5 + d - 1 - 719_468;
    plx_os::i18n::local_calendar_date(days * 86_400 + clock)
}

impl PartialEq for SocialView {
    fn eq(&self, other: &Self) -> bool { self.revision == other.revision }
}
impl std::fmt::Debug for SocialView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "SocialView({})", self.revision) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_time_is_a_day() {
        // noon in UTC is the same day from UTC-11 to UTC+11
        assert_eq!(super::local_day("2026-09-26T12:00:00.000Z"), Some([2026, 9, 26]));
        assert_eq!(super::local_day("2024-02-29T12:00:00Z"), Some([2024, 2, 29]));
        assert_eq!((super::local_day(""), super::local_day("soon")), (None, None));
    }
}
