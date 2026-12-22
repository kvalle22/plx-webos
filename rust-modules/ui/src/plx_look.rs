//! **PlxTizen's look on LG** — the switches that turn Płyń's screens into the Samsung app's
//! (plx-tizen `docs/LG-PLAN.md`). Every change our fork makes to an upstream screen reads one of
//! these, so a merge from upstream shows our edits as one-line guards beside a name from here.

/// The clock at the top bar's right end. The Samsung app has none (LG-PLAN §2).
pub const TOP_BAR_CLOCK: bool = false;
/// The "Hold [OK] for options" capsule. The Samsung app has none (LG-PLAN §3.13, the user).
pub const HOLD_HINT: bool = false;
/// The bookmark disc beside the hero's Play. The Samsung hero has Play and Info only (LG-PLAN §2).
pub const HERO_WATCHLIST_DISC: bool = false;
/// The Live TV tab in the strip. Hidden like the Samsung app's (LG-PLAN §2).
pub const LIVE_TV_TAB: bool = false;
/// The Watchlist tab as a word ("Watchlist"), not Płyń's bookmark icon (LG-PLAN §3.2).
pub const WATCHLIST_TAB_WORD: bool = true;
/// The hero's details line in our form (`Movie · 2009 · PG-13`, `S2 · E5 · Episode title · TV-14`) with
/// the summary under it, up to three lines (LG-PLAN §3.3), instead of Płyń's facts band.
pub const HERO_LINE: bool = true;
/// The hero's page dots centred on the screen under the buttons, the `›` alone after Info
/// (LG-PLAN §3.3), instead of Płyń's dots-then-chevron row after Info.
pub const HERO_DOTS_CENTRED: bool = true;
/// Every Home row is a row of posters, Continue Watching and episode shelves included, and the first
/// row no longer rests on the hero's page: Down opens the rows view (LG-PLAN §3.4, §3.5, §3.10).
pub const HOME_POSTER_ROWS: bool = true;
/// Under the focused Home poster, from its left edge: the title (an episode's show) with an amber ▶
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
/// The rows view stands on the Graphite gradient, not on the focused poster's colours (LG-PLAN §3.1).
pub const ROWS_ON_THEME: bool = true;
/// Graphite `linear-gradient(160deg, #2e3138, #232529 55%, #1a1b1f)`, as the wash's four corners.
/// ponytail: one theme; the other nine come with Settings → Theme.
pub const GRAPHITE_TOP: [f32; 4] = [0.180, 0.192, 0.220, 1.0];
pub const GRAPHITE_MID: [f32; 4] = [0.137, 0.145, 0.161, 1.0];
pub const GRAPHITE_FOOT: [f32; 4] = [0.102, 0.106, 0.122, 1.0];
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

/// Our own words, where Płyń's locales have none: English, and Spanish as the Samsung app has it.
pub mod words {
    fn es() -> bool { plx_os::i18n::current().language() == plx_os::i18n::Language::Es }
    pub fn exit_question() -> &'static std::ffi::CStr { if es() { c"¿Salir de PlxTizen?" } else { c"Exit PlxTizen?" } }
    pub fn exit() -> &'static std::ffi::CStr { if es() { c"Salir" } else { c"Exit" } }
    pub fn cancel() -> &'static std::ffi::CStr { if es() { c"Cancelar" } else { c"Cancel" } }
}
