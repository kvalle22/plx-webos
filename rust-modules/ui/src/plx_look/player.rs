//! Switches for the player (worker E): plx-tizen docs/LG-WORKERS.md.

/// The player's controls are our package (`appkit/src/hud_format/fixtures/plxtizen`), not Płyń's `builtin:classic`.
pub const HUD: bool = true;
/// The title line's height in our package, and in no other: what tells our title block from another package's.
pub const TITLE_LEAD: f32 = 62.0;
/// The title's logo above its line (`.osd.has-logo .osd-title img`).
pub const LOGO_W: f32 = 499.2;
pub const LOGO_H: f32 = 162.0;
/// The line under the logo, and the air between.
pub const LINE_H: f32 = 34.0;
pub const LOGO_GAP: f32 = 14.0;
/// The focused knob (`.osd.bar-focused .osd-knob`), and how far over the timeline the time left stands.
pub const KNOB: f32 = 32.4;
pub const REMAIN_UP: f32 = 40.0;
/// The timeline's height in our package.
pub const TRACK_H: f32 = 6.0;
