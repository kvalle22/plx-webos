//! **Settings > Background** (plx-tizen `src/prefs.ts` `bgBlur`, `ui/sections.ts`): behind Home's rows and the tabs,
//! the focused title's art, blurred by the server, under a flat tint. Off (the default) is the theme's gradient.
//!
//! A page keeps one [`FocusArt`], calls [`FocusArt::update`] each tick with the focused title's server and art, and
//! [`FocusArt::draw`] right after its ground. With the setting Off both do nothing.
use crate::{Painter, Rect};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// The blur asked of the server (0 is sharp); this value is Off. The application sets it, like the theme.
const OFF: u8 = u8::MAX;
static BLUR: AtomicU8 = AtomicU8::new(OFF);

pub fn set(blur: Option<u8>) { BLUR.store(blur.unwrap_or(OFF), Relaxed); }
pub fn blur() -> Option<u8> { Some(BLUR.load(Relaxed)).filter(|b| *b != OFF) }

/// How long the focus rests on a title before its art is asked for, so a held key loads nothing.
const REST_MS: u32 = 250;
const FADE_S: f32 = 0.35;
const TINT: [f32; 4] = [20.0 / 255.0, 16.0 / 255.0, 30.0 / 255.0, 0.55];

/// Which picture: the server, its art path with the blur ([`blurred`]), the size asked for.
type Key = (u16, String, i32, i32);

/// `art` as the image store's key for a blurred copy; `Client::image_transcode_path` turns the mark into
/// the transcoder's own `blur`.
pub fn blurred(art: &str, blur: u8) -> String { format!("{art}#blur={blur}") }

#[derive(Default)]
pub struct FocusArt {
    /// The title the focus is on, and since when.
    focused: Option<Key>,
    since: u32,
    /// The picture up, the one it fades out over, and how far in it is.
    shown: Option<Key>,
    under: Option<Key>,
    fade: f32,
}

impl FocusArt {
    fn tex(key: &Key) -> (u32, f32, f32) { crate::widgets::resolve_tex_wh_on(key.0, &key.1, key.2, key.3, 0) }

    /// `focused` is the focused title's server and art path (`None`: off the rows, the picture stays).
    pub fn update(&mut self, focused: Option<(u16, &str)>, now_ms: u32, dt: f32) {
        let Some(blur) = blur() else {
            *self = Self::default();
            return;
        };
        if let Some((srv, art)) = focused.filter(|(_, art)| !art.is_empty()) {
            // the server blurs the picture it makes, in its pixels: 40 at half size is the strong look
            let (w, h) = if blur == 40 { (640, 360) } else { (1280, 720) };
            let same = self.focused.as_ref().is_some_and(|k| k.0 == srv && k.2 == w && k.1.strip_prefix(art) == Some(&format!("#blur={blur}")));
            if !same {
                self.focused = Some((srv, blurred(art, blur), w, h));
                self.since = now_ms;
            }
        }
        if self.focused != self.shown && now_ms.wrapping_sub(self.since) >= REST_MS {
            // up once it has arrived: until then the old picture stays
            if self.focused.as_ref().is_some_and(|k| Self::tex(k).0 != 0) {
                self.under = self.shown.take();
                self.shown.clone_from(&self.focused);
                self.fade = 0.0;
            }
        }
        if self.shown.is_some() && self.fade < 1.0 {
            self.fade = (self.fade + dt / FADE_S).min(1.0);
            plx_machine::motion::report::note_motion();
            if self.fade >= 1.0 { self.under = None; }
        }
    }

    /// The picture and its tint over the page's ground.
    pub fn draw(&self, p: Painter) {
        let Some(shown) = &self.shown else { return };
        let layer = |key: &Key, a: f32| {
            let (tex, w, h) = Self::tex(key);
            if tex != 0 {
                p.tex_uv(tex, Rect::FULL.cover_uv(w, h, crate::Crop::Centre), Rect::FULL, 0.0, [1.0, 1.0, 1.0, a]);
            }
        };
        if let Some(under) = &self.under { layer(under, 1.0); }
        layer(shown, self.fade);
        let tint = [TINT[0], TINT[1], TINT[2], TINT[3] * if self.under.is_some() { 1.0 } else { self.fade }];
        p.rect(Rect::FULL, 0.0, tint, tint, 0.0);
    }
}
