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
/// Chapter starts on the timeline while the chapters are open (`.osd-tick`, `.osd-tick.lit`), and the lit one's glow.
pub const TICK: f32 = 10.8;
pub const TICK_LIT: f32 = 19.4;
pub const TICK_GLOW: f32 = 26.0;
/// The mark under the chapter that is playing (`.osd-chap.current`).
pub const NOW_H: f32 = 6.5;
pub const NOW: [f32; 4] = [0.898, 0.627, 0.051, 1.0];
/// Left / Right on the timeline: the seek lands once the keys have been quiet this long (`SEEK_COMMIT_MS`), and OK this
/// soon after it means "yes, there", not pause (`CONFIRM_GRACE_MS`).
pub const LAND_MS: u32 = 700;
pub const GRACE_MS: u32 = 1500;
/// A tap whose key-up never came counts as let go after this.
pub const TAP_LOST_MS: u32 = 1200;
/// Our held Left / Right crosses a film faster than Plyn's (`holdStep`).
pub const HOLD_TIMES: i64 = 4;
/// The most episodes the row under the chapters lists.
pub const EPISODES: usize = 24;
/// The row's two names ("Chapters" is Plyn's own word).
pub fn episodes() -> &'static str { super::library::words::pick("Episodes", "Episodios") }

/// What a video without chapters of its own shows (`data/src/metadata/plx_scenes.rs`).
pub fn scenes() -> &'static str { super::library::words::pick("Scenes", "Escenas") }
pub fn scene(n: i64) -> String { format!("{} {n}", super::library::words::pick("Scene", "Escena")) }

/// The Up Next card (`.upnext`), its foot where it stands clear of the timeline, and what is in it.
pub const CARD_W: f32 = 499.2;
pub const CARD_X: f32 = 1344.0;
pub const CARD_FOOT: f32 = 712.8;
pub const CARD_PAD: f32 = 17.3;
pub const CARD_STILL_H: f32 = 241.9;
pub const CARD_BTN_H: f32 = 55.0;
pub const CARD_FILL: [f32; 4] = [0.196, 0.188, 0.22, 0.93];
pub mod words {
    use crate::plx_look::library::words::pick;
    pub fn up_next() -> &'static str { pick("UP NEXT", "A CONTINUACIÓN") }
    pub fn play_now(left: Option<i64>) -> String {
        let now = pick("Play now", "Reproducir ahora");
        left.map_or_else(|| now.to_owned(), |n| format!("{now} · {n}"))
    }
    pub fn cancel() -> &'static str { pick("Cancel", "Cancelar") }
    pub fn go_to_episode() -> &'static str { pick("Go to Episode", "Ir al episodio") }
    pub fn only_normal() -> &'static str { pick("This video only plays at normal speed", "Este video solo se reproduce a velocidad normal") }
    pub fn transcode() -> &'static str { pick("Transcode", "Transcodificar") }
}
