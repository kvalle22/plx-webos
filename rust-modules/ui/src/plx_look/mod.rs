//! **PlxTizen's look on LG** — the switches that turn Płyń's screens into the Samsung app's
//! (plx-tizen `docs/LG-PLAN.md`). Every change our fork makes to an upstream screen reads one of
//! these, so a merge from upstream shows our edits as one-line guards beside a name from here.
//!
//! This file is shared: Home, the rows, the menus, the themes. Each other module has its own file (one
//! worker each, plx-tizen docs/LG-WORKERS.md).

pub mod backdrop;
pub mod find;
pub mod library;
pub mod news;
pub mod player;
pub mod setup;
pub mod activity;
pub mod ask;
pub mod social;
pub mod themes;
pub mod title;

/// **Our glass** on every button at rest (`style.css` `.glass`, plx-tizen docs/BUGS.md F-075): a tint lighter at the top
/// and a soft shadow, and no line round it, where Plyn draws a white edge. Off in tests, which grade Plyn's faces.
pub const GLASS: bool = !cfg!(any(test, feature = "test-support"));
/// `linear-gradient(white 24%, 8%, 3%)` over `rgba(22, 22, 32, .3)`, flattened into its two ends.
pub const GLASS_TOP: [f32; 4] = [0.529, 0.529, 0.549, 0.454];
pub const GLASS_FOOT: [f32; 4] = [0.144, 0.144, 0.181, 0.314];
/// The chosen one of a set (`.nav-item.current`).
pub const GLASS_ON_TOP: [f32; 4] = [1.0, 1.0, 1.0, 0.36];
pub const GLASS_ON_FOOT: [f32; 4] = [1.0, 1.0, 1.0, 0.14];
/// Its shadow: how far down, how soft, how dark.
pub const GLASS_SHADOW: (f32, f32, f32) = (8.6, 26.0, 0.35);

/// The clock at the top bar's right end. The Samsung app has none (LG-PLAN §2).
pub const TOP_BAR_CLOCK: bool = false;
/// The "Hold [OK] for options" capsule. The Samsung app has none (LG-PLAN §3.13, the user).
pub const HOLD_HINT: bool = false;
/// The bookmark disc beside the hero's Play. The Samsung hero has Play and Info only (LG-PLAN §2).
pub const HERO_WATCHLIST_DISC: bool = false;
/// The Live TV tab in the strip. Hidden like the Samsung app's (LG-PLAN §2).
pub const LIVE_TV_TAB: bool = false;
/// The Watchlist tab as a word ("Watchlist"). Off: Płyń's bookmark icon, as the user prefers (2026-12-25; the Samsung app is to follow).
pub const WATCHLIST_TAB_WORD: bool = false;
/// The hero's details line in our form (`Movie · 2009 · PG-13`, `S2 · E5 · Episode title · TV-14`) with
/// the summary under it, up to three lines (LG-PLAN §3.3), instead of Płyń's facts band.
pub const HERO_LINE: bool = true;
/// The hero's page dots centred on the screen under the buttons, the `›` alone after Info
/// (LG-PLAN §3.3), instead of Płyń's dots-then-chevron row after Info.
pub const HERO_DOTS_CENTRED: bool = true;
/// Every Home row is a row of posters, Continue Watching and episode shelves included, and the first
/// row no longer rests on the hero's page: Down opens the rows view (LG-PLAN §3.4, §3.5, §3.10).
pub const HOME_POSTER_ROWS: bool = true;
/// **Our poster row, for any screen:** `RowStyle::PLX_POSTERS` with `captions::plx_poster_label` and
/// `captions::plx_poster_policy`, and `widgets::plx_new_episodes` for the count. The constants from here to
/// `HOME_ROW_AIR` are its metrics.
///
/// Under the focused poster, from its left edge: the title (an episode's show) with an amber ▶
/// once started, over `S1 · E3 · 23 min left`, the time left, or the year (LG-PLAN §3.5).
pub const HOME_CAPTION: bool = true;
/// The label's metrics, from the Samsung app's `.row-label` (style.css): its title box starts this far
/// under the poster's RESTING bottom edge (the 1.19 zoom takes the first 36 of it).
pub const HOME_LABEL_DROP: f32 = 56.0;
/// ...its lines' sizes (2.8vh, 2.4vh)...
pub const HOME_TITLE_SIZE: i32 = 30;
pub const HOME_SUB_SIZE: i32 = 26;
/// ...and how much further apart they stand than Płyń's two caption lines.
pub const HOME_SUB_DROP: f32 = 7.0;
/// Air under each Home row, label included: every row is 602 px apart, focused or not (5vh title,
/// 23.5vw posters, 9vh label), so nothing opens or moves when a row takes focus.
pub const HOME_ROW_AIR: f32 = 127.0;
/// The hero's two shades, from the foot and from the left (LG-PLAN §3.1), instead of the vignette.
pub const HERO_SHADES: bool = true;
/// Every browsing page (Home's rows, a library, Search, the Watchlist, a person) stands on the theme's
/// gradient, not on the focused poster's colours (LG-PLAN §3.1).
pub const ROWS_ON_THEME: bool = true;
/// The watched mark: a white disc with a black ✓ (LG-PLAN §3.6), instead of a bare tick on a veil.
pub const WATCHED_DISC: bool = true;
/// The Watchlist as Home's last row (LG-PLAN §3.4), in the slot upstream gives Live TV's recent channels.
pub const HOME_WATCHLIST_ROW: bool = true;
/// Holding OK on a card opens our bar along the bottom (LG-PLAN §3.7), not the panel beside the card.
pub const OPTIONS_BAR: bool = true;
/// The avatar's menu hangs under the avatar with the profile's name on top (LG-PLAN §3.8). Płyń's own
/// Watch Party (not our Watch together) and its updater (it installs stock Płyń) are left out.
pub const AVATAR_MENU: bool = true;
/// Back on the hero asks "Exit PlxTizen?" (LG-PLAN §3.9) instead of showing the TV's own Home.
pub const EXIT_QUESTION: bool = true;
/// Back held this long goes Home from anywhere (LG-PLAN §3.10).
pub const HOLD_BACK_HOME_MS: u32 = 3_000;

/// Settings > Watchlist: the tab, Home's row and the options-bar button. The application sets it from the stored
/// choice, like [`themes::set`]; a screen reads `inputs.session.plx().watchlist`.
static WATCHLIST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn set_watchlist(on: bool) { WATCHLIST.store(on, std::sync::atomic::Ordering::Relaxed); }
pub fn watchlist() -> bool { WATCHLIST.load(std::sync::atomic::Ordering::Relaxed) }

/// Settings > Hide spoilers, for the player: the Up Next card and the Episodes row. Set like [`set_watchlist`].
static HIDE_SPOILERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_hide_spoilers(on: bool) { HIDE_SPOILERS.store(on, std::sync::atomic::Ordering::Relaxed); }
/// The picture to ask for an episode: blurred by the server while the viewer hides spoilers and has not started it.
pub fn episode_still(thumb: &str, watched: bool, resume_ms: i64) -> std::borrow::Cow<'_, str> {
    still_for(HIDE_SPOILERS.load(std::sync::atomic::Ordering::Relaxed), thumb, watched, resume_ms)
}
fn still_for(hide: bool, thumb: &str, watched: bool, resume_ms: i64) -> std::borrow::Cow<'_, str> {
    if hide && !thumb.is_empty() && !watched && resume_ms <= 0 { backdrop::blurred(thumb, 10).into() } else { thumb.into() }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_an_episode_not_started_is_blurred_and_only_when_asked() {
        let still = |hide, watched, resume| super::still_for(hide, "/t/1", watched, resume).into_owned();
        assert_eq!(still(true, false, 0), "/t/1#blur=10");
        assert_eq!(still(true, true, 0), "/t/1");
        assert_eq!(still(true, false, 5_000), "/t/1");
        assert_eq!(still(false, false, 0), "/t/1");
        assert_eq!(super::still_for(true, "", false, 0), "", "no picture stays no picture");
    }
}

/// A focused pill or tab: its fill and the ink on it (style.css `.lib-pill.focused`).
pub const FOCUS_FILL: [f32; 4] = [0.945, 0.925, 0.914, 1.0];
pub const FOCUS_INK: [f32; 4] = [0.067, 0.067, 0.067, 1.0];

/// Our own words, where Płyń's locales have none: English, and Spanish as the Samsung app has it.
pub mod words {
    fn es() -> bool { plx_os::i18n::current().language() == plx_os::i18n::Language::Es }
    pub fn exit_question() -> &'static std::ffi::CStr { if es() { c"¿Salir de PlxTizen?" } else { c"Exit PlxTizen?" } }
    pub fn exit() -> &'static std::ffi::CStr { if es() { c"Salir" } else { c"Exit" } }
    pub fn ok() -> &'static std::ffi::CStr { c"OK" }
    pub fn cancel() -> &'static std::ffi::CStr { if es() { c"Cancelar" } else { c"Cancel" } }
}
