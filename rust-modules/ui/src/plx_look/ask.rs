//! PlxTizen fork: **a line to type**, over whatever asked for it (plx-tizen `askText`): the box at the top, clear of the television's
//! keyboard. The application raises the keyboard, feeds the box and takes the answer (`src/app/plx_ask.rs`).
use std::sync::Mutex;

use plx_machine::machine::{Measure, TextEdit};

use crate::text_buffer::TextBuffer;
use crate::{theme, Painter, Rect};

struct Ask { title: String, copy: String, hint: String, text: TextBuffer }
static ASK: Mutex<Option<Ask>> = Mutex::new(None);
fn ask() -> std::sync::MutexGuard<'static, Option<Ask>> { ASK.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }

const BOX: Rect = Rect { x: 460.0, y: 120.0, w: 1000.0, h: 300.0 };
const FIELD: Rect = Rect { x: 508.0, y: 292.0, w: 904.0, h: 80.0 };
const SIZE: i32 = 32;

/// Ask for a line; `text` is already in the box, `hint` shows in an empty one.
pub fn open(title: &str, copy: &str, hint: &str, text: &str) {
    *ask() = Some(Ask { title: title.into(), copy: copy.into(), hint: hint.into(), text: TextBuffer::new(text.to_owned(), usize::MAX) });
}
pub fn on() -> bool { ask().is_some() }
pub fn edit(edit: &TextEdit) { if let Some(ask) = &mut *ask() { ask.text.edit(edit) } }
/// The box closes; what was in it.
pub fn close() -> Option<String> { ask().take().map(|ask| ask.text.into_text().split_whitespace().collect::<Vec<_>>().join(" ")) }

pub fn draw(measure: &dyn Measure) {
    let ask = ask();
    let Some(ask) = &*ask else { return };
    let p = Painter::root();
    p.rect(Rect::FULL, 0.0, [0.0, 0.0, 0.0, 0.6], [0.0, 0.0, 0.0, 0.6], 0.0);
    p.shadow_outside(BOX, 24.0, 54.0, 21.6, theme::with_a(theme::CARD_SHADOW, 0.6));
    p.rrect(BOX, 24.0, 24.0, [0.196, 0.188, 0.22, 0.98]);
    let line = |text: &str, y: f32, size: i32, bold: i32, a: f32| {
        let (run, _) = measure.fit_line_measured(text, FIELD.w, size, bold != 0);
        p.text(run.as_ptr(), FIELD.x, y, size, theme::with_a(theme::TINT_WHITE, a), 0, bold);
    };
    line(&ask.title, BOX.y + 36.0, 38, 1, 1.0);
    line(&ask.copy, BOX.y + 102.0, 26, 0, 0.75);
    p.rrect(FIELD, 16.0, 16.0, [0.945, 0.925, 0.914, 1.0]);
    let empty = ask.text.text().is_empty();
    let shown = if empty { ask.hint.clone() } else { ask.text.with_insertion_marker("|") };
    // the end of a long line is where the typing is
    let mut from = 0;
    while measure.width_str(&shown[from..], SIZE, false) > FIELD.w - 48.0 {
        from += shown[from..].chars().next().map_or(1, char::len_utf8);
        if from >= shown.len() { break }
    }
    let (run, _) = measure.fit_line_measured(&shown[from..], FIELD.w - 40.0, SIZE, false);
    let ink = [0.067, 0.067, 0.067, if empty { 0.5 } else { 1.0 }];
    p.text(run.as_ptr(), FIELD.x + 24.0, plx_gfx::text::text_vcenter_y(SIZE, 0, FIELD.cy()), SIZE, ink, 0, 0);
}

pub mod words {
    use crate::plx_look::library::words::pick;
    pub fn search_for() -> &'static str { pick("Search for", "Buscar") }
    pub fn copy() -> &'static str { pick("The server looks for subtitles matching these words.", "El servidor busca subtítulos que coincidan con estas palabras.") }
    pub fn this_title() -> &'static str { pick("This title", "Este título") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_typed_comes_back_once_in_one_line() {
        open("a", "b", "c", "iron ");
        edit(&TextEdit::Commit(" man  3 ".into()));
        assert!(on());
        assert_eq!((close().as_deref(), close()), (Some("iron man 3"), None));
    }
}
