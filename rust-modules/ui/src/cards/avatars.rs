//! [`AvatarRow`] — the profile picker's circular avatar row, a public wrapper over the L0
//! `card_row` primitives (as [`SampleRow`](super::SampleRow) is for a still poster row). It is not a card section: the
//! roster has no captions, no hold menu and no paging, so it is `Focusable` geometry plus a
//! spring cache and the two tile bodies, kept here so the picker names no L0 primitive.

use plx_machine::machine::{EntryId, GroupId, Measure};

use crate::card_row::{self, CardRow, RowStyle, TileLabel};
use crate::geom::Shelf;
use crate::widgets::Art;
use crate::{Painter, Rect};

use crate::plx_look::setup::SIGN_IN;
const RING: f32 = 5.4;

/// The avatar row's animation cache (focus-scale and scroll springs) and its centring margin. A
/// render cache, not logical state: the engine owns WHICH avatar is focused.
pub struct AvatarRow {
    row: CardRow,
    sty: RowStyle,

}

impl AvatarRow {
    /// The avatars' style: a circular tile, the same shelf motion the poster rows use.
    pub const STYLE: RowStyle = if SIGN_IN {
        RowStyle { w: 226.8, h: 226.8, gap: 67.0, radius: 113.4, focus_scale: 259.2 / 226.8, ..RowStyle::PROFILES }
    } else { RowStyle::PROFILES };

    pub fn new() -> Self {
        Self { row: CardRow::new(), sty: Self::STYLE }
    }

    /// The first tile's left edge before scroll (the picker centres a short roster).
    pub fn set_margin_x(&mut self, x: f32) {
        self.sty = Self::STYLE;
        self.sty.margin_x = x;
    }

    /// Advance the springs one tick towards `focused` of `n` avatars.
    pub fn update(&mut self, n: usize, focused: Option<usize>, dt: f32) {
        self.row.update(n, focused, &self.sty, dt);
    }

    pub fn scroll_x(&self) -> f32 {
        self.row.scroll_x()
    }

    /// The row as the frame's `Focusable` view: the tile formula `draw` places by.
    pub fn focusable(&self, n: usize, row_y: f32, group: GroupId, entry: EntryId, extent: Rect) -> Shelf<'_> {
        Shelf {
            row: &self.row,
            n,
            sty: &self.sty,
            row_y,
            size: (self.sty.w, self.sty.h),
            pitch: self.sty.w + self.sty.gap,
            group,
            entry,
            extent,
        }
    }

    /// Paint avatar `i` whose settled rect is `base`; returns the drawn (scaled) rect, which is
    /// also the hit-map stop's. The click dip matches the frame's pressed owner to this avatar's
    /// key, so an abandoned press springs back on the original avatar even after focus moves.
    /// The caller paints the focused avatar last.
    pub fn draw<K: PartialEq>(&self, p: Painter, i: usize, base: Rect, art: Art, focused: bool, measure: &dyn Measure, press: &plx_machine::machine::PressRead<K>, key: &plx_machine::machine::FocusKey<K>) -> Rect {
        let dip = press.dip_of(key);
        if focused {
            let sc = self.row.scale(i) * dip;
            let rect = base.scaled(sc);
            card_row::draw_focused(p, art, rect, sc, &self.sty, None, &TileLabel::default(), measure);
            if SIGN_IN {
                // ours: a white ring around the focused picture
                let r = Rect::new(rect.x - RING, rect.y - RING, rect.w + 2.0 * RING, rect.h + 2.0 * RING);
                p.rring(r, r.w * 0.5, RING, crate::theme::TEXT_PRIMARY);
            }
            rect
        } else {
            let sc = self.row.scale(i) * dip;
            let rect = base.scaled(sc);
            card_row::draw_tile(p, art, rect, sc, &self.sty, None);
            rect
        }
    }
}

impl Default for AvatarRow {
    fn default() -> Self {
        Self::new()
    }
}
