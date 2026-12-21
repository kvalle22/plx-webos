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
