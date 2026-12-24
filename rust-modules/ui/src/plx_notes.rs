//! PlxTizen fork: **notes** in the top-right corner, over whatever is showing, the player included (plx-tizen
//! `src/ui/notes.ts`): who joined, an invite, something the app has to say. Newest on top; each slides in, stays five
//! seconds and fades. They take no keys. The application steps and draws them (`app/run.rs`); [`show`] is for any thread.
use std::sync::Mutex;

use plx_machine::machine::Measure;

use crate::{icons, theme, Painter, Rect};

/// Whose picture a note shows: the server that fetches it, and its address.
pub type Picture = (u16, String);

struct Note {
    text: String,
    /// The person it is about: their picture, or their initial. None: the people mark.
    who: Option<String>,
    picture: Option<Picture>,
    /// When the frame loop first saw it.
    born: Option<u32>,
}

static NOTES: Mutex<Vec<Note>> = Mutex::new(Vec::new());

const MOST: usize = 3;
const STAY_MS: u32 = 5_000;
const MOVE_MS: u32 = 350;
// style.css `.together-notes`, `.together-note`
const TOP: f32 = 43.2;
const RIGHT: f32 = 1843.2;
const FACE: f32 = 54.0;
const PAD: f32 = 8.6;
const FACE_GAP: f32 = 17.3;
const TAIL: f32 = 28.1;
const GAP: f32 = 13.0;
const SLIDE: f32 = 57.6;
const SIZE: i32 = 25;
const MOST_TEXT: f32 = 900.0;
const FILL: [f32; 4] = [0.11, 0.094, 0.165, 0.92];
const FACE_FILL: [f32; 4] = [0.227, 0.208, 0.314, 1.0];
const AMBER: [f32; 4] = [0.898, 0.627, 0.051, 1.0];
const INK: [f32; 4] = [0.067, 0.067, 0.067, 1.0];

fn notes() -> std::sync::MutexGuard<'static, Vec<Note>> { NOTES.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }

/// Show `text`. `who`: the person it is about, with their picture if there is one.
pub fn show(text: impl Into<String>, who: Option<&str>, picture: Option<Picture>) {
    let mut all = notes();
    all.insert(0, Note { text: text.into(), who: who.map(str::to_owned), picture, born: None });
    all.truncate(MOST);
}

/// One frame's look at the clock. Answers whether the notes have to be drawn again.
pub fn step(now: u32) -> bool { step_all(&mut notes(), now) }

fn step_all(all: &mut Vec<Note>, now: u32) -> bool {
    let before = all.len();
    let mut moving = false;
    all.retain_mut(|n| {
        let age = now.wrapping_sub(*n.born.get_or_insert(now));
        // a little past the slide, so its last frame is the one at rest
        moving |= age <= MOVE_MS + 50 || age >= STAY_MS;
        age < STAY_MS + MOVE_MS
    });
    moving || all.len() != before
}

/// How much of a note is there, 0 to 1, at `age`.
fn shown(age: u32) -> f32 {
    let part = |ms: u32| (ms as f32 / MOVE_MS as f32).min(1.0);
    let t = if age < STAY_MS { part(age) } else { 1.0 - part(age - STAY_MS) };
    1.0 - (1.0 - t) * (1.0 - t)
}

pub fn draw(now: u32, measure: &dyn Measure) {
    let mut y = TOP;
    for n in notes().iter() {
        let on = n.born.map_or(0.0, |born| shown(now.wrapping_sub(born)));
        let (run, w) = measure.fit_line_measured(&n.text, MOST_TEXT, SIZE, false);
        let h = FACE + 2.0 * PAD;
        let w = PAD + FACE + FACE_GAP + w + TAIL;
        let r = Rect::new(RIGHT - w, y, w, h);
        y += h + GAP;
        if on <= 0.0 { continue }
        let p = Painter::root().alpha(on).translate(SLIDE * (1.0 - on), 0.0);
        p.shadow_outside(r, h * 0.5, 32.4, 10.8, theme::with_a(theme::CARD_SHADOW, 0.45));
        p.rrect(r, h * 0.5, h * 0.5, FILL);
        let face = Rect::new(r.x + PAD, r.y + PAD, FACE, FACE);
        let middle = |size: i32, bold: i32| plx_gfx::text::text_vcenter_y(size, bold, r.cy());
        match &n.who {
            None => {
                p.rrect(face, FACE * 0.5, FACE * 0.5, AMBER);
                icons::draw(p, icons::Icon::Group, Rect::new(face.x + 10.8, face.y + 10.8, 32.4, 32.4), INK);
            }
            Some(who) => {
                p.rrect(face, FACE * 0.5, FACE * 0.5, FACE_FILL);
                let initial: String = who.chars().next().into_iter().flat_map(char::to_uppercase).collect();
                let (letter, lw) = measure.fit_line_measured(&initial, FACE, SIZE, false);
                p.text(letter.as_ptr(), face.cx() - lw * 0.5, middle(SIZE, 0), SIZE, theme::TEXT_PRIMARY, 0, 0);
                if let Some((sid, key)) = &n.picture {
                    let (tex, tw, th) = crate::widgets::resolve_tex_wh_on(*sid, key, 128, 128, 0);
                    if tex != 0 { p.tex_uv(tex, face.cover_uv(tw, th, crate::Crop::Centre), face, FACE * 0.5, theme::TINT_WHITE) }
                }
            }
        }
        p.text(run.as_ptr(), face.x + FACE + FACE_GAP, middle(SIZE, 0), SIZE, theme::TEXT_PRIMARY, 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(text: &str) -> Note { Note { text: text.into(), who: None, picture: None, born: None } }

    #[test]
    fn a_note_slides_in_rests_without_frames_and_goes() {
        let mut all = vec![note("a")];
        assert!(step_all(&mut all, 1_000), "it comes in");
        assert!(!step_all(&mut all, 3_000), "at rest it asks for no frame");
        assert!(step_all(&mut all, 6_100), "it fades");
        assert!(step_all(&mut all, 6_400) && all.is_empty(), "the frame without it is asked for");
        assert!(!step_all(&mut all, 6_500));
        assert_eq!((shown(0), shown(MOVE_MS), shown(STAY_MS + MOVE_MS)), (0.0, 1.0, 0.0));
    }

    #[test]
    fn the_newest_is_on_top_and_three_are_kept() {
        for text in ["1", "2", "3", "4"] { show(text, None, None); }
        let texts: Vec<String> = std::mem::take(&mut *notes()).into_iter().map(|n| n.text).collect();
        assert_eq!(texts, ["4", "3", "2"]);
    }
}
