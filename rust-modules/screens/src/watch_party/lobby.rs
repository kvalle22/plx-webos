//! PlxTizen fork: **the room before it plays** (plx-tizen `src/main.ts` `lobbyHtml`, `waitingScreen`, `style.css` `.together-*`): the
//! title's art blurred behind, its poster, who is here and how far each has got, and the host's Start and Invite friends or a guest's
//! way out. [`super::PartyPage`] shows it while there is a room; this file says what stands where, and draws it.
use plx_appkit::watch_party::{Here, Load, PartyView, Phase};
use plx_machine::machine::Measure;
use plx_ui::plx_look::backdrop::blurred;
use plx_ui::plx_look::social::words;
use plx_ui::widgets::resolve_tex_wh_on;
use plx_ui::{theme, Crop, Painter, Rect};

use super::RowId;

// style.css, at 1080 lines (1vh = 10.8)
const POSTER: (f32, f32) = (324.0, 486.0);
const POSTER_GAP: f32 = 64.8;
const POSTER_R: f32 = 15.1;
const WIDEST: f32 = 1612.8;
const HEAD: i32 = 50;
const HEAD_H: f32 = 62.0;
const HEAD_GAP: f32 = 10.8;
const TITLE: i32 = 30;
const TITLE_H: f32 = 38.0;
const CODE: i32 = 130;
const CODE_H: f32 = 162.0;
const CODE_TOP: f32 = 43.2;
const CODE_TRACK: f32 = 16.2;
const COPY: i32 = 28;
const COPY_H: f32 = 39.3;
const COPY_GAP: f32 = 28.0;
const PEOPLE_GAP: f32 = 32.4;
const SLOT: f32 = 183.6;
const FACE: f32 = 118.8;
const NAME: i32 = 25;
const NAME_TOP: f32 = FACE + 10.8;
const NAME_H: f32 = 31.0;
const LOAD: i32 = 21;
const LOAD_TOP: f32 = NAME_TOP + NAME_H + 4.3;
const PEOPLE_H: f32 = LOAD_TOP + 26.0;
const BTN_TOP: f32 = 43.2;
const BTN_H: f32 = 65.2;
const BTN_PAD: f32 = 38.9;
const BTN_GAP: f32 = 21.6;

const SHADE: [f32; 4] = [20.0 / 255.0, 16.0 / 255.0, 30.0 / 255.0, 0.6];
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const AMBER: [f32; 4] = [0.898, 0.627, 0.051, 1.0];
const POSTER_FILL: [f32; 4] = [0.227, 0.208, 0.314, 1.0];
const FOCUS_FILL: [f32; 4] = [0.945, 0.925, 0.914, 1.0];
const FOCUS_INK: [f32; 4] = [0.067, 0.067, 0.067, 1.0];
const READY: [f32; 4] = [0.49, 0.863, 0.541, 1.0];
const FAILED: [f32; 4] = [1.0, 0.541, 0.502, 1.0];

/// The buttons, left to right: Start and Invite friends for who made the room, the way out for who joined.
pub(super) fn buttons(view: &PartyView) -> Vec<(RowId, &'static str)> {
    match view.here {
        // it has started, and our player isn't open
        Here::Away if view.in_room() => vec![(RowId::Watch, words::watch()), (RowId::Leave, words::back_leaves())],
        Here::NoCopy if view.in_room() => vec![(RowId::SearchAgain, words::search_again()), (RowId::Leave, words::back_leaves())],
        _ if view.lobby => vec![(RowId::Start, words::start()), (RowId::Invite, words::invite_section())],
        _ => vec![(RowId::Leave, words::back_leaves())],
    }
}

/// The line under the code, or in its place.
fn copy(view: &PartyView) -> String {
    let title = || view.media.as_ref().map(|m| m.title.as_str()).unwrap_or_default();
    match view.here {
        _ if view.phase == Phase::Connecting && !view.lobby => words::connecting().to_owned(),
        Here::NoCopy => words::not_on_servers(title()),
        Here::Away => words::starting().to_owned(),
        _ if view.lobby => words::lobby_copy().to_owned(),
        _ => words::waiting(view.host_name().unwrap_or(words::the_host())),
    }
}

/// `text` over at most `most` lines of `width`; what doesn't fit ends in an ellipsis.
fn lines(text: &str, width: f32, size: i32, most: usize, measure: &dyn Measure) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let longer = out.last().map(|line| format!("{line} {word}"));
        match longer {
            Some(line) if out.len() == most || measure.width_str(&line, size, false) <= width => *out.last_mut().expect("a line") = line,
            _ => out.push(word.to_owned()),
        }
    }
    out
}

pub(super) struct Laid {
    poster: Option<Rect>,
    /// The middle of the text column, and how wide it may be.
    cx: f32,
    width: f32,
    head_y: f32,
    title: (f32, Vec<String>),
    code_y: Option<f32>,
    copy: (f32, Vec<String>),
    /// Where each person's column starts, and its width.
    people: (f32, f32, f32),
    pub(super) buttons: Vec<(RowId, &'static str, Rect)>,
}

/// Everything in its place: poster and column side by side, in the middle of the screen.
pub(super) fn lay(view: &PartyView, measure: &dyn Measure) -> Laid {
    let has_poster = !view.look.poster.is_empty();
    let beside = if has_poster { POSTER.0 + POSTER_GAP } else { 0.0 };
    let most = WIDEST - beside;
    let title = lines(view.media.as_ref().map(|m| m.title.as_str()).unwrap_or_default(), most, TITLE, 2, measure);
    let copy = lines(&copy(view), most, COPY, 3, measure);
    let labels: Vec<(RowId, &'static str, f32)> = buttons(view).into_iter().map(|(id, text)| (id, text, measure.width_str(text, COPY, false) + 2.0 * BTN_PAD)).collect();
    let row = labels.iter().map(|b| b.2).sum::<f32>() + BTN_GAP * labels.len().saturating_sub(1) as f32;
    let n = view.people.len() as f32;
    let slot = if n > 0.0 { SLOT.min(most / n) } else { 0.0 };
    let widest = |of: &[String], size: i32| of.iter().map(|l| measure.width_str(l, size, false)).fold(0.0, f32::max);
    let width = [widest(&title, TITLE), widest(&copy, COPY), row, slot * n, measure.width_str(words::title(), HEAD, true)].into_iter().fold(0.0, f32::max).min(most);

    // down the column, from its own top
    let mut y = HEAD_H;
    let title_y = y + HEAD_GAP;
    if !title.is_empty() { y = title_y + TITLE_H * title.len() as f32 }
    let code_y = view.lobby.then_some(y + CODE_TOP);
    if let Some(code) = code_y { y = code + CODE_H }
    let copy_y = y + if code_y.is_some() { PEOPLE_GAP } else { COPY_GAP };
    y = copy_y + COPY_H * copy.len() as f32;
    let people_y = y + PEOPLE_GAP;
    if n > 0.0 { y = people_y + PEOPLE_H }
    let row_y = y + BTN_TOP;
    let top = (1080.0 - row_y - BTN_H) * 0.5;

    let left = (1920.0 - beside - width) * 0.5;
    let cx = left + beside + width * 0.5;
    let mut x = cx - row * 0.5;
    Laid {
        poster: has_poster.then(|| Rect::new(left, (1080.0 - POSTER.1) * 0.5, POSTER.0, POSTER.1)),
        cx, width,
        head_y: top,
        title: (top + title_y, title),
        code_y: code_y.map(|y| top + y),
        copy: (top + copy_y, copy),
        people: (cx - slot * n * 0.5, top + people_y, slot),
        buttons: labels.into_iter().map(|(id, text, w)| {
            let at = Rect::new(x, top + row_y, w, BTN_H);
            x += w + BTN_GAP;
            (id, text, at)
        }).collect(),
    }
}

/// `text` in the middle of `cx`, in a line `h` high from `y`.
fn run(p: Painter, text: &str, cx: f32, y: f32, h: f32, size: i32, bold: bool, ink: [f32; 4], width: f32, measure: &dyn Measure) {
    let (line, w) = measure.fit_line_measured(text, width, size, bold);
    p.text(line.as_ptr(), cx - w * 0.5, plx_gfx::text::text_vcenter_y(size, i32::from(bold), y + h * 0.5), size, ink, 0, i32::from(bold));
}

pub(super) fn draw(p: Painter, view: &PartyView, focus: Option<RowId>, measure: &dyn Measure) {
    let look = &view.look;
    p.rect(Rect::FULL, 0.0, BLACK, BLACK, 0.0);
    if !look.art.is_empty() {
        let (tex, w, h) = resolve_tex_wh_on(look.sid, &blurred(&look.art, 30), 1280, 720, 0);
        if tex != 0 { p.tex_uv(tex, Rect::FULL.cover_uv(w, h, Crop::Centre), Rect::FULL, 0.0, theme::TINT_WHITE) }
    }
    p.rect(Rect::FULL, 0.0, SHADE, SHADE, 0.0);
    let laid = lay(view, measure);
    if let Some(r) = laid.poster {
        p.shadow_outside(r, POSTER_R, 54.0, 21.6, theme::with_a(BLACK, 0.6));
        p.rrect(r, POSTER_R, POSTER_R, POSTER_FILL);
        let (tex, w, h) = resolve_tex_wh_on(look.sid, &look.poster, 480, 720, 0);
        if tex != 0 { p.tex_uv(tex, r.cover_uv(w, h, Crop::Centre), r, POSTER_R, theme::TINT_WHITE) }
    }
    let white = theme::TINT_WHITE;
    let line = |text: &str, y: f32, h: f32, size: i32, bold: bool, ink: [f32; 4]| run(p, text, laid.cx, y, h, size, bold, ink, laid.width, measure);
    line(words::title(), laid.head_y, HEAD_H, HEAD, true, white);
    for (i, text) in laid.title.1.iter().enumerate() { line(text, laid.title.0 + TITLE_H * i as f32, TITLE_H, TITLE, false, theme::with_a(white, 0.8)) }
    if let Some(y) = laid.code_y {
        if view.phase == Phase::Connecting { line(words::connecting(), y, CODE_H, COPY, false, white) } else { draw_code(p, &view.code, laid.cx, y, measure) }
    }
    for (i, text) in laid.copy.1.iter().enumerate() { line(text, laid.copy.0 + COPY_H * i as f32, COPY_H, COPY, false, white) }
    let (x, y, slot) = laid.people;
    for (i, person) in view.people.iter().enumerate() {
        let cx = x + slot * (i as f32 + 0.5);
        let mine = view.look.people.get(i);
        plx_ui::plx_widgets::face(p, look.sid, &person.name, mine.map_or("", |m| m.0.as_str()), Rect::new(cx - FACE * 0.5, y, FACE, FACE), 54, measure);
        run(p, &person.name, cx, y + NAME_TOP, NAME_H, NAME, false, white, slot - 6.0, measure);
        let (text, ink) = match mine.and_then(|m| m.1) {
            Some(Load::Ready) => (words::ready().to_owned(), READY),
            Some(Load::Failed) => (words::failed().to_owned(), FAILED),
            Some(Load::Buffering(pct)) => (words::buffering(pct), theme::with_a(white, 0.72)),
            None => continue,
        };
        run(p, &text, cx, y + LOAD_TOP, 26.0, LOAD, false, ink, slot + 20.0, measure);
    }
    for (id, text, r) in &laid.buttons {
        let on = focus == Some(*id);
        if on { p.rrect(*r, BTN_H * 0.5, BTN_H * 0.5, FOCUS_FILL) } else { plx_ui::plx_widgets::glass(p, *r, false) }
        run(p, text, r.cx(), r.y, r.h, COPY, false, if on { FOCUS_INK } else { white }, r.w, measure);
    }
}

/// The lobby over the player that loads the title behind it: the page's own picture, its first button lit.
pub fn cover(view: &PartyView, measure: &dyn Measure) { draw(Painter::root(), view, buttons(view).first().map(|b| b.0), measure) }

/// The six digits, spaced out, a gap between the threes.
fn draw_code(p: Painter, code: &str, cx: f32, y: f32, measure: &dyn Measure) {
    let digits: Vec<(String, f32)> = code.chars().map(|c| (c.to_string(), measure.width_str(&c.to_string(), CODE, true) + CODE_TRACK)).collect();
    let mut x = cx - digits.iter().map(|d| d.1).sum::<f32>() * 0.5;
    for (digit, w) in digits {
        run(p, &digit, x + w * 0.5, y, CODE_H, CODE, true, AMBER, w, measure);
        x += w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plx_appkit::watch_party::{Person, RoomLook, RoomMedia};

    struct Even;
    impl Measure for Even {
        fn width(&self, s: &std::ffi::CStr, size: i32, _: bool) -> f32 { s.to_bytes().len() as f32 * size as f32 * 0.5 }
        fn cap_h(&self, size: i32) -> f32 { size as f32 * 0.7 }
        fn line_h(&self, size: i32) -> f32 { size as f32 * 1.25 }
    }
    fn person(name: &str, host: bool) -> Person { Person { peer: name.into(), name: name.into(), you: false, host, status: None } }
    fn room(lobby: bool, title: &str, people: usize) -> PartyView {
        PartyView {
            phase: Phase::Room, lobby, code: "741 961".into(),
            media: Some(RoomMedia { title: title.into(), year: None, episode: None, duration_ms: None }),
            people: (0..people).map(|i| person("Ana", i == 0)).collect(),
            look: RoomLook { poster: "/t".into(), ..RoomLook::default() },
            ..PartyView::default()
        }
    }

    #[test]
    fn everything_fits_the_screen_whatever_the_title_and_however_many() {
        for (lobby, title, people) in [(true, "Up", 1), (false, "Up", 2), (true, "A very long title that goes on and on, and on, and on, with no end in sight, or so it seems, until it ends at last", 12)] {
            let laid = lay(&room(lobby, title, people), &Even);
            let poster = laid.poster.expect("a poster");
            let last = laid.buttons.last().expect("a button").2;
            assert!(poster.x >= 0.0 && laid.cx + laid.width * 0.5 <= 1920.0, "{title}");
            assert!(laid.head_y >= 0.0 && last.y + last.h <= 1080.0, "{title}: {} to {}", laid.head_y, last.y + last.h);
            assert!((poster.x + laid.cx + laid.width * 0.5 - 1920.0).abs() < 1.0, "in the middle");
            assert!(laid.title.1.len() <= 2 && laid.code_y.is_some() == lobby);
        }
    }

    #[test]
    fn nothing_moves_when_the_code_comes() {
        let there = room(true, "Up", 1);
        let making = PartyView { phase: Phase::Connecting, code: String::new(), ..there.clone() };
        let at = |view: &PartyView| {
            let laid = lay(view, &Even);
            (laid.poster, laid.head_y, laid.title, laid.code_y, laid.copy, laid.people, laid.buttons)
        };
        assert!(at(&making) == at(&there));
    }

    #[test]
    fn the_host_starts_and_invites_and_a_guest_leaves() {
        let ids = |view: &PartyView| buttons(view).into_iter().map(|b| b.0).collect::<Vec<_>>();
        assert_eq!(ids(&room(true, "Up", 1)), [RowId::Start, RowId::Invite]);
        assert_eq!(ids(&room(false, "Up", 2)), [RowId::Leave]);
        assert_eq!(ids(&PartyView { here: Here::Away, ..room(false, "Up", 2) }), [RowId::Watch, RowId::Leave]);
        assert_eq!(ids(&PartyView { phase: Phase::Connecting, ..PartyView::default() }), [RowId::Leave]);
    }
}
