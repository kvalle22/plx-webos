//! PlxTizen fork: the small pieces several of our screens draw (plx-tizen docs/LG-WORKERS.md, Foundation).
use crate::{icons::Svg, theme, Painter, Rect};
use plx_machine::machine::Measure;

/// A person's picture in a circle, over their initial (`style.css` `.together-face`, `.settings-avatar`). `size`: the initial's.
pub fn face(p: Painter, sid: u16, name: &str, picture: &str, r: Rect, size: i32, measure: &dyn Measure) {
    let round = r.w * 0.5;
    p.rrect(r, round, round, [0.227, 0.208, 0.314, 1.0]);
    let (tex, w, h) = if picture.is_empty() { (0, 0.0, 0.0) } else { crate::widgets::resolve_tex_wh_on(sid, picture, 256, 256, 0) };
    if tex != 0 { return p.tex_uv(tex, r.cover_uv(w, h, crate::Crop::Centre), r, round, crate::theme::TINT_WHITE) }
    let initial: String = name.chars().next().into_iter().flat_map(char::to_uppercase).collect();
    let (letter, w) = measure.fit_line_measured(&initial, r.w, size, false);
    p.text(letter.as_ptr(), r.cx() - w * 0.5, plx_gfx::text::text_vcenter_y(size, 0, r.cy()), size, crate::theme::TINT_WHITE, 0, 0);
}

/// Our glass (`plx_look::GLASS_TOP`) on a round or pill shaped button at rest; `on`: the chosen one of a set.
pub fn glass(p: Painter, r: Rect, on: bool) {
    use crate::plx_look::{GLASS_FOOT, GLASS_ON_FOOT, GLASS_ON_TOP, GLASS_TOP};
    glass_shadow(p, r);
    let (top, foot) = if on { (GLASS_ON_TOP, GLASS_ON_FOOT) } else { (GLASS_TOP, GLASS_FOOT) };
    p.face_rimmed(r, r.h * 0.5, None, top, foot, [0.0; 4], 0.0, 0.0, None);
}

/// The glass's shadow, outside the shape only: the glass is see-through.
pub fn glass_shadow(p: Painter, r: Rect) {
    let (dy, blur, a) = crate::plx_look::GLASS_SHADOW;
    p.shadow_outside(r, r.h * 0.5, blur, dy, theme::with_a(theme::CARD_SHADOW, a));
}

/// The pill of the grid's bar, the person page's switch and the seasons (style.css `.lib-pill`): `Label · value ⌄`.
pub struct Pill<'a> {
    /// The words before the dot, or the whole pill when there is no value.
    pub label: &'a str,
    pub value: Option<&'a str>,
    /// Drawn after the words (`Icon::ChevronDown` on a pill that opens a list).
    pub icon: Option<crate::icons::Icon>,
}

pub const PILL_H: f32 = 54.0;
const PILL_ICON: f32 = 24.0;
const PILL_ICON_GAP: f32 = 10.8;

/// A pill's type and the room around it. A bar too long for the screen steps down (`.tight`, `.tighter`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PillSize {
    pub text: i32,
    /// Inside the pill, before the words and after them.
    pub left: f32,
    pub right: f32,
    /// Between two pills.
    pub gap: f32,
}
pub const PILL_SIZES: [PillSize; 3] = [
    PillSize { text: 28, left: 25.9, right: 19.4, gap: 26.9 },
    PillSize { text: 24, left: 19.4, right: 15.1, gap: 17.3 },
    PillSize { text: 21, left: 15.1, right: 11.9, gap: 11.5 },
];

impl Pill<'_> {
    fn lead(&self) -> String { if self.value.is_some() { format!("{} \u{b7} ", self.label) } else { self.label.to_owned() } }

    pub fn width(&self, measure: &dyn Measure) -> f32 { self.width_at(PILL_SIZES[0], None, measure) }

    /// [`Self::width`] at another size, with a glyph (`mark`) before the words.
    pub fn width_at(&self, size: PillSize, mark: Option<Svg<'_>>, measure: &dyn Measure) -> f32 {
        let run = |s: &str, bold| measure.fit_line_measured(s, f32::INFINITY, size.text, bold).1;
        let glyph = PILL_ICON_GAP + PILL_ICON;
        run(&self.lead(), false) + self.value.map_or(0.0, |v| run(v, true))
            + self.icon.map_or(0.0, |_| glyph) + mark.map_or(0.0, |_| glyph) + size.left + size.right
    }

    /// `on`: the chosen one of a set while the focus is elsewhere.
    pub fn draw(&self, p: Painter, x: f32, y: f32, focused: bool, on: bool, measure: &dyn Measure) -> Rect {
        self.draw_at(p, x, y, PILL_SIZES[0], None, focused, on, measure)
    }

    /// [`Self::draw`] at another size, with a glyph (`mark`) before the words.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_at(&self, p: Painter, x: f32, y: f32, size: PillSize, mark: Option<Svg<'_>>, focused: bool, on: bool, measure: &dyn Measure) -> Rect {
        let r = Rect::new(x, y, self.width_at(size, mark, measure), PILL_H);
        let (ground, ink, strong) = if focused { (crate::plx_look::FOCUS_FILL, crate::plx_look::FOCUS_INK, crate::plx_look::FOCUS_INK) }
            else { ([1.0, 1.0, 1.0, if on { 0.24 } else { 0.07 }], [1.0, 1.0, 1.0, if on { 1.0 } else { 0.82 }], [1.0; 4]) };
        if focused { p.rrect(r, PILL_H * 0.5, PILL_H * 0.5, ground) } else { glass(p, r, on) }
        let y = plx_gfx::text::text_vcenter_y(size.text, 0, r.cy());
        let mut at = r.x + size.left;
        if let Some(mark) = mark {
            crate::icons::draw_svg(p, mark, Rect::new(at, r.cy() - PILL_ICON * 0.5, PILL_ICON, PILL_ICON), ink);
            at += PILL_ICON + PILL_ICON_GAP;
        }
        let (lead, w) = measure.fit_line_measured(&self.lead(), f32::INFINITY, size.text, false);
        p.text(lead.as_ptr(), at, y, size.text, ink, 0, 0);
        at += w;
        if let Some(v) = self.value {
            let (run, w) = measure.fit_line_measured(v, f32::INFINITY, size.text, true);
            p.text(run.as_ptr(), at, y, size.text, strong, 0, 1);
            at += w;
        }
        if let Some(icon) = self.icon {
            crate::icons::draw(p, icon, Rect::new(at + PILL_ICON_GAP, r.cy() - PILL_ICON * 0.5, PILL_ICON, PILL_ICON), ink);
        }
        r
    }
}

/// What a small tile (`RowStyle::PLX_SMALL`) wears besides its picture, for a source's `overlay`: the white ring
/// outside the focused one and two lines under every one, each cut to the tile (style.css `.stile-*`).
pub fn small_tile(p: Painter, tile: &crate::cards::Tile, title: &str, sub: &str, measure: &dyn Measure) {
    const RING: f32 = 5.0;
    let r = tile.rect;
    if tile.focused {
        p.rring(Rect::new(r.x - RING, r.y - RING, r.w + 2.0 * RING, r.h + 2.0 * RING), tile.radius + RING, RING, [1.0; 4]);
    }
    let w = crate::cards::RowStyle::PLX_SMALL.w; // at rest, so a zoom re-cuts nothing
    let mut y = r.y + r.h + 10.0;
    for (text, size, ink) in [(title, 24, theme::TEXT_PRIMARY), (sub, 21, [1.0, 1.0, 1.0, 0.75])] {
        if !text.is_empty() {
            let (run, _) = measure.fit_line_measured(text, w, size, false);
            p.text(run.as_ptr(), r.x, y, size, ink, 0, 0);
        }
        y += size as f32 + 7.0;
    }
}
