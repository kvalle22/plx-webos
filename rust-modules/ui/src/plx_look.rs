//! **PlxTizen's look on LG** — the switches that turn Płyń's screens into the Samsung app's
//! (plx-tizen `docs/LG-PLAN.md`). Every change our fork makes to an upstream screen reads one of
//! these, so a merge from upstream shows our edits as one-line guards beside a name from here.

/// The clock at the top bar's right end. The Samsung app has none (LG-PLAN §2).
pub const TOP_BAR_CLOCK: bool = false;
/// The "Hold [OK] for options" capsule. The Samsung app has none (LG-PLAN §3.13, the user).
pub const HOLD_HINT: bool = false;
/// The bookmark disc beside the hero's Play. The Samsung hero has Play and Info only (LG-PLAN §2).
pub const HERO_WATCHLIST_DISC: bool = false;
