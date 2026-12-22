//! The Samsung app's ten themes (plx-tizen `src/style.css` `[data-theme]`): a page background
//! `linear-gradient(160deg, top 0%, mid 55%, foot 100%)` and an accent each.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    /// The Samsung app's own id (`prefs.ts` THEMES), what a stored choice names.
    pub id: &'static str,
    pub top: [f32; 4],
    pub mid: [f32; 4],
    pub foot: [f32; 4],
    pub accent: [f32; 4],
}

const fn rgb(hex: u32) -> [f32; 4] {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, 1.0]
}

/// In the order Settings lists them.
pub const THEMES: [Theme; 10] = [
    Theme { id: "amber", top: rgb(0x3a2a1a), mid: rgb(0x2a2024), foot: rgb(0x1c1a2a), accent: rgb(0xe5a00d) },
    Theme { id: "slate", top: rgb(0x3d4064), mid: rgb(0x35324f), foot: rgb(0x3b2e48), accent: rgb(0xb3a6ff) },
    Theme { id: "midnight", top: rgb(0x1e2a4a), mid: rgb(0x18203a), foot: rgb(0x241a3a), accent: rgb(0x7fa8ff) },
    Theme { id: "ocean", top: rgb(0x1f3b5c), mid: rgb(0x1b2a45), foot: rgb(0x2b1f45), accent: rgb(0x5cc8ff) },
    Theme { id: "teal", top: rgb(0x12343b), mid: rgb(0x0f2a33), foot: rgb(0x1d2440), accent: rgb(0x3fd6c6) },
    Theme { id: "forest", top: rgb(0x1f3a2e), mid: rgb(0x1a2a2a), foot: rgb(0x1d2233), accent: rgb(0x6fd68f) },
    Theme { id: "aubergine", top: rgb(0x4a2340), mid: rgb(0x33203f), foot: rgb(0x1f1d3a), accent: rgb(0xe07fc8) },
    Theme { id: "crimson", top: rgb(0x4a1f2a), mid: rgb(0x2e1c2c), foot: rgb(0x1b1b2e), accent: rgb(0xff6b7f) },
    Theme { id: "indigo", top: rgb(0x3b2a7a), mid: rgb(0x2a2358), foot: rgb(0x1a1d3d), accent: rgb(0xa58bff) },
    Theme { id: "graphite", top: rgb(0x2e3138), mid: rgb(0x232529), foot: rgb(0x1a1b1f), accent: rgb(0xc8ccd4) },
];
const DEFAULT: usize = 9; // Graphite

/// The choice in effect. The application sets it from the stored preference ([`set`]); drawing reads it.
static CURRENT: AtomicUsize = AtomicUsize::new(DEFAULT);

pub fn current() -> Theme { THEMES[CURRENT.load(Relaxed)] }

/// Take the theme `id`; an unknown one is Graphite.
pub fn set(id: &str) { CURRENT.store(THEMES.iter().position(|t| t.id == id).unwrap_or(DEFAULT), Relaxed); }

impl Theme {
    /// The gradient at `t` of its length, 0..1.
    fn at(self, t: f32) -> [f32; 4] {
        if t < 0.55 { crate::theme::mix(self.top, self.mid, t / 0.55) } else { crate::theme::mix(self.mid, self.foot, (t - 0.55) / 0.45) }
    }

    /// The page background as a full-screen wash's corners (top left, top right, bottom right, bottom left):
    /// where each corner of a 16:9 panel falls on a 160 degree gradient.
    pub fn corners(self) -> [[f32; 4]; 4] { [self.top, self.at(0.393), self.foot, self.at(0.607)] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_run_from_the_top_left_to_the_bottom_right() {
        for t in THEMES {
            let [tl, tr, br, bl] = t.corners();
            assert_eq!((tl, br), (t.top, t.foot));
            assert!(tr != bl && tr != tl && bl != br, "{}", t.id);
        }
        assert_eq!(THEMES[DEFAULT].id, "graphite");
    }
}
