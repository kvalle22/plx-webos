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

/// **The lower quality on offer** (`.skipintro.offer`): one pill over the picture. The application sets it and takes the answer.
pub mod offer {
    use crate::{theme, Painter, Rect};
    use std::sync::Mutex;

    static LABEL: Mutex<Option<String>> = Mutex::new(None);
    const RIGHT: f32 = 1843.2;
    const H: f32 = 66.0;
    const PAD: f32 = 36.7;
    const SIZE: i32 = 30;
    /// The pill's foot over the bare picture, and over the controls.
    const FOOT: [f32; 2] = [907.2, 626.4];
    const FILL: [f32; 4] = [0.945, 0.925, 0.914, 1.0];
    const INK: [f32; 4] = [0.067, 0.067, 0.067, 1.0];

    fn label() -> std::sync::MutexGuard<'static, Option<String>> { LABEL.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }
    /// Show this quality on offer, or nothing. Answers whether that is a change.
    pub fn set(quality: Option<String>) -> bool {
        let mut label = label();
        let new = *label != quality;
        *label = quality;
        new
    }
    pub fn on() -> bool { label().is_some() }

    pub fn draw(controls: bool, measure: &dyn plx_machine::machine::Measure) {
        let Some(quality) = label().clone() else { return };
        let text = super::super::library::words::pick("Buffering? Switch to {quality}", "¿Se detiene mucho? Cambiar a {quality}").replace("{quality}", &quality);
        let (run, w) = measure.fit_line_measured(&text, 1200.0, SIZE, false);
        let r = Rect::new(RIGHT - w - 2.0 * PAD, FOOT[usize::from(controls)] - H, w + 2.0 * PAD, H);
        let p = Painter::root();
        p.shadow_outside(r, H * 0.5, 32.4, 10.8, theme::with_a(theme::CARD_SHADOW, 0.45));
        p.rrect(r, 32.4, 32.4, FILL);
        p.text(run.as_ptr(), r.x + PAD, plx_gfx::text::text_vcenter_y(SIZE, 0, r.cy()), SIZE, INK, 0, 0);
    }
}

/// A logo's colour for the timeline (`src/ui/util.ts` `logoTint`): the hue most of its vivid texels share (12 bins), averaged and brought to
/// full brightness for the dark player. `None` for a logo that is mostly white, grey or black: the timeline stays white.
pub fn logo_tint(rgba: &[u8]) -> Option<[f32; 4]> {
    let mut bins = [[0.0f32; 4]; 12]; // weight, then r g b by weight
    let (mut opaque, mut vivid) = (0u32, 0u32);
    let step = (rgba.len() / 4 / 16_384).max(1); // enough of a big logo
    for px in rgba.chunks_exact(4).step_by(step).filter(|px| px[3] >= 128) {
        opaque += 1;
        let [r, g, b] = [px[0], px[1], px[2]].map(f32::from);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let s = if max > 0.0 { (max - min) / max } else { 0.0 };
        if s < 0.15 || max < 64.0 { continue } // pastels count, greys and silvers don't
        vivid += 1;
        let d = max - min;
        let h = if max == r { ((g - b) / d + 6.0) % 6.0 } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
        let w = s * max / 255.0;
        let bin = &mut bins[(h * 2.0) as usize % 12];
        for (sum, v) in bin.iter_mut().zip([1.0, r, g, b]) { *sum += v * w }
    }
    if opaque == 0 || (vivid as f32) < opaque as f32 * 0.3 { return None }
    let [_, r, g, b] = bins.into_iter().max_by(|a, b| a[0].total_cmp(&b[0]))?;
    let k = r.max(g).max(b);
    Some([r / k, g / k, b / k, 1.0])
}

#[cfg(test)]
mod tint_tests {
    use super::logo_tint;

    #[test]
    fn a_vivid_logo_gives_its_colour_and_a_silver_one_none() {
        let px = |n: usize, c: [u8; 4]| c.repeat(n);
        let yellow = [px(60, [200, 180, 0, 255]), px(40, [255, 255, 255, 255]), px(500, [255, 0, 0, 0])].concat();
        let tint = logo_tint(&yellow).unwrap();
        assert!((tint[0] - 1.0).abs() < 0.01 && (tint[1] - 0.9).abs() < 0.01 && tint[2] < 0.01, "{tint:?}");
        assert_eq!(logo_tint(&[px(80, [190, 192, 200, 255]), px(20, [220, 10, 10, 255])].concat()), None, "silver with a little red");
        assert!(logo_tint(&px(50, [255, 190, 205, 255])).is_some(), "a pastel counts");
        assert_eq!(logo_tint(&px(50, [255, 0, 0, 10])), None, "nothing to see");
    }
}
