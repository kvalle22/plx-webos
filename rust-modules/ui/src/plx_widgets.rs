//! PlxTizen fork: the small pieces several of our screens draw (plx-tizen docs/LG-WORKERS.md, Foundation).
use crate::{theme, Painter, Rect};
use plx_machine::machine::Measure;

/// The pill of the grid's bar, the person page's switch and the seasons (style.css `.lib-pill`): `Label · value ⌄`.
pub struct Pill<'a> {
    /// The words before the dot, or the whole pill when there is no value.
    pub label: &'a str,
    pub value: Option<&'a str>,
    /// Drawn after the words (`Icon::ChevronDown` on a pill that opens a list).
    pub icon: Option<crate::icons::Icon>,
}

pub const PILL_H: f32 = 54.0;
const PILL_SIZE: i32 = 28;
const PILL_PAD: f32 = 26.0;
const PILL_ICON: f32 = 28.0;
const PILL_ICON_GAP: f32 = 8.0;

impl Pill<'_> {
    fn lead(&self) -> String { if self.value.is_some() { format!("{} \u{b7} ", self.label) } else { self.label.to_owned() } }

    pub fn width(&self, measure: &dyn Measure) -> f32 {
        let run = |s: &str, bold| measure.fit_line_measured(s, f32::INFINITY, PILL_SIZE, bold).1;
        run(&self.lead(), false) + self.value.map_or(0.0, |v| run(v, true))
            + self.icon.map_or(0.0, |_| PILL_ICON_GAP + PILL_ICON) + 2.0 * PILL_PAD
    }

    /// `on`: the chosen one of a set while the focus is elsewhere.
    pub fn draw(&self, p: Painter, x: f32, y: f32, focused: bool, on: bool, measure: &dyn Measure) -> Rect {
        let r = Rect::new(x, y, self.width(measure), PILL_H);
        let (ground, ink) = if focused { ([0.925, 0.922, 0.941, 1.0], [0.133, 0.133, 0.133, 1.0]) }
            else { ([1.0, 1.0, 1.0, if on { 0.24 } else { 0.10 }], [1.0, 1.0, 1.0, if on { 1.0 } else { 0.82 }]) };
        p.rrect(r, PILL_H * 0.5, PILL_H * 0.5, ground);
        let y = plx_gfx::text::text_vcenter_y(PILL_SIZE, 0, r.cy());
        let (lead, w) = measure.fit_line_measured(&self.lead(), f32::INFINITY, PILL_SIZE, false);
        p.text(lead.as_ptr(), r.x + PILL_PAD, y, PILL_SIZE, ink, 0, 0);
        let mut at = r.x + PILL_PAD + w;
        if let Some(v) = self.value {
            let (run, w) = measure.fit_line_measured(v, f32::INFINITY, PILL_SIZE, true);
            p.text(run.as_ptr(), at, y, PILL_SIZE, ink, 0, 1);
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
