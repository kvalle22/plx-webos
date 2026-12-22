//! PlxTizen's Search page (plx-tizen docs/LG-WORKERS.md C1, `src/ui/search.ts`): our field, messages, row titles and
//! what stands under a small tile. LG's keyboard does the typing.
use super::*;
use plx_data::pms::{PmsMovie, KIND_EPISODE};
use plx_ui::label::{Label, VAlign};
use plx_ui::plx_look::find::{self, words};
use plx_ui::{theme, Painter};
use std::ffi::CString;

pub(super) const FIELD_SIZE: i32 = 32;
/// The text's room inside the box.
pub(super) const FIELD_PAD: f32 = 21.6;
const CARET: (f32, f32) = (3.0, 37.0);
const MESSAGE_SIZE: i32 = 30;

/// The two lines under a tile: an episode is its show, then `S1 · E3 · Title`.
pub(super) fn lines(m: &PmsMovie) -> (&str, String) {
    if m.kind == KIND_EPISODE {
        let title = if m.show_title.is_empty() { &m.title } else { &m.show_title };
        let code = words::episode_code(m.season_index, m.ep_index);
        return (title, [code.as_str(), m.title.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" \u{b7} "));
    }
    (&m.title, if m.year > 0 { m.year.to_string() } else { String::new() })
}

/// The box and the query in it. `hot` is how far it has the focus; `run` slides so that the caret shows.
pub(super) fn field<H: SearchLike>(f: &mut DrawFrame<'_, '_, H>, p: Painter, text: (&CString, f32), blank: bool, dx: (f32, f32), hot: f32, caret: bool) {
    let r = layout::FIELD;
    p.rrect(r, 15.0, 15.0, [1.0, 1.0, 1.0, 0.10 + 0.08 * hot]);
    p.rring(r, 15.0, 2.2 + 2.0 * hot, [1.0, 1.0, 1.0, 0.25 + 0.75 * hot]);
    let inner = Rect::new(r.x + FIELD_PAD, r.y, r.w - 2.0 * FIELD_PAD, r.h);
    let _clip = f.clip(p, inner);
    let placeholder = CString::new(words::search()).unwrap_or_default();
    let (run, x, a) = if blank { (&placeholder, inner.x + if caret { 8.0 } else { 0.0 }, 0.5) } else { (text.0, inner.x + dx.0, 1.0) };
    Label::new(run.as_ptr(), FIELD_SIZE, theme::with_a(theme::TEXT_PRIMARY, a)).draw(p, Rect::new(x, r.y, 0.0, r.h));
    if caret {
        let at = if blank { inner.x } else { inner.x + dx.1 };
        p.rrect(Rect::new(at, r.cy() - CARET.1 * 0.5, CARET.0, CARET.1), 0.5, 0.5, theme::TEXT_PRIMARY);
    }
}

/// The one line of the results' room while there is nothing in it (`.search-msg`).
pub(super) fn message(p: Painter, words: &str, measure: &dyn plx_machine::machine::Measure) {
    let (run, _) = measure.fit_line_measured(words, layout::FIELD.w.max(1728.0), MESSAGE_SIZE, false);
    Label::new(run.as_ptr(), MESSAGE_SIZE, [1.0, 1.0, 1.0, 0.7]).v(VAlign::CapTop)
        .draw(p, Rect::new(plx_ui::consts::MARGIN_X, layout::CONTENT_TOP + 30.0, 0.0, 0.0));
}

pub(super) use find::row_title;
