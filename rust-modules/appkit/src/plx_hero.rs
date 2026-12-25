//! PlxTizen fork: **the hero of our title page** (plx-tizen `src/ui/detail.ts` `heroHtml`, style.css `.dt-*`), drawn by the
//! Detail page and by the page of a title no server has. It hangs from the bottom of the screen: each row stands on the one
//! under it, so a missing row leaves no hole.
use crate::plx_marks;
use plx_data::metadata::{Rating, RatingArt};
use plx_machine::machine::Measure;
use plx_ui::consts::{MARGIN_X, SCR_H, SCR_W};
use plx_ui::hero_logo::{HeroLogo, LogoRung};
use plx_ui::icons::{self, Icon};
use plx_ui::label::HAlign;
use plx_ui::plx_look::title as look;
use plx_ui::text_view::TextView;
use plx_ui::{Painter, Rect};

const LINE_H: f32 = 36.5;
const LINE_SIZE: i32 = 29;
const BADGE_SIZE: i32 = 24;
const BADGE_H: f32 = 33.0;
const SCORES_H: f32 = 34.0;
const SCORE_SIZE: i32 = 27;
const SUMMARY_SIZE: i32 = 28;
pub const SUMMARY_LEAD: f32 = 39.3;
const SUMMARY_PAD: f32 = 8.6;
const SUMMARY_SIDE: f32 = 13.0;
const FACTS_H: f32 = 34.0;
const FACTS_SIZE: i32 = 27;
const CREDITS_W: f32 = 652.8;
const CREDITS_LEAD: f32 = 39.15;
pub const LINK_H: f32 = 49.7;
const LINK_SIZE: i32 = 25;
const LINK_PAD: f32 = 23.8;
const LINK_ICON: f32 = 24.0;
const LINK_ICON_GAP: f32 = 10.8;
const LINK_GAP: f32 = 13.0;
pub const BTN_H: f32 = 64.8;
const BTN_ICON: f32 = 28.0;
const BTN_GAP: f32 = 15.1;
const BTN_SIZE: i32 = 29;
const WHITE: [f32; 4] = [1.0; 4];

const fn white(a: f32) -> [f32; 4] { [1.0, 1.0, 1.0, a] }

/// A badge after the first line: its words, and whether it is a ring (an edition, CC) or a plate (`1080p`).
pub struct Badge {
    pub text: String,
    pub ring: bool,
}

/// What the hero says. The page builds it from its item; nothing here is measured or placed yet.
pub struct Hero<'a> {
    pub sid: u16,
    pub logo: &'a str,
    pub title: &'a str,
    pub line: Vec<String>,
    pub badges: Vec<Badge>,
    pub ratings: &'a [Rating],
    pub summary: &'a str,
    pub facts: Vec<String>,
    /// `Directed by …`, `Starring …`.
    pub credits: Vec<String>,
    pub links: bool,
    /// Where the buttons end.
    pub foot: f32,
}

/// The rows' places, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rows {
    pub logo_foot: f32,
    pub line: f32,
    pub scores: f32,
    pub summary: Rect,
    pub facts: f32,
    pub links: f32,
    pub buttons: f32,
}

/// The stack, from the bottom up: `lines` of summary, and whether there are scores and links.
pub fn rows(foot: f32, lines: usize, scores: bool, links: bool) -> Rows {
    let buttons = foot - BTN_H;
    let links_y = buttons - 28.1 - LINK_H;
    let facts = if links { links_y - 23.8 } else { buttons - 28.1 } - FACTS_H;
    let h = 2.0 * SUMMARY_PAD + lines as f32 * SUMMARY_LEAD;
    let summary = facts - 19.4 - h;
    let scores_y = summary - 8.6 - SCORES_H;
    let line = if scores { scores_y - 15.1 } else { summary - 8.6 } - LINE_H;
    Rows {
        logo_foot: line - 25.9,
        line,
        scores: scores_y,
        summary: Rect::new(MARGIN_X - SUMMARY_SIDE, summary, look::TEXT_W + 2.0 * SUMMARY_SIDE, h),
        facts,
        links: links_y,
        buttons,
    }
}

fn summary_view<'a>(text: &'a str, measure: &'a dyn Measure) -> TextView<'a> {
    TextView::new(text, SUMMARY_SIZE, white(0.9)).with_measure(measure).leading(SUMMARY_LEAD).max_lines(3)
}

/// One run in the line box `[y, y + h]`; its width.
fn run(p: Painter, text: &str, x: f32, y: f32, h: f32, size: i32, ink: [f32; 4], bold: bool, measure: &dyn Measure) -> f32 {
    let (text, w) = measure.fit_line_measured(text, f32::INFINITY, size, bold);
    p.text(text.as_ptr(), x, plx_gfx::text::text_vcenter_y(size, i32::from(bold), y + h * 0.5), size, ink, 0, i32::from(bold));
    w
}

/// Words with a dot between them (`.dt-line i`), cut at `right`; where they end.
fn dotted(p: Painter, parts: &[String], y: f32, h: f32, size: i32, ink: [f32; 4], right: f32, measure: &dyn Measure) -> f32 {
    let mut x = MARGIN_X;
    for (i, part) in parts.iter().filter(|s| !s.is_empty()).enumerate() {
        if i > 0 { x += 13.0 + run(p, "\u{b7}", x + 13.0, y, h, size, white(0.6), false, measure) + 13.0; }
        if x >= right { break }
        let part = measure.fit_line(part, right - x, size, false);
        x += run(p, &part.to_string_lossy(), x, y, h, size, ink, false, measure);
    }
    x
}

pub fn draw_badge(p: Painter, x: f32, cy: f32, badge: &Badge, measure: &dyn Measure) -> f32 {
    let w = badge_w(badge, measure);
    let r = Rect::new(x, cy - BADGE_H * 0.5, w, BADGE_H);
    if badge.ring { p.rring(r, 6.5, 2.7, white(0.85)) } else { p.rrect(r, 6.5, 6.5, white(0.28)) }
    run(p, &badge.text, x + 10.8, r.y, r.h, BADGE_SIZE, WHITE, true, measure);
    w
}

fn badge_w(badge: &Badge, measure: &dyn Measure) -> f32 {
    measure.fit_line_measured(&badge.text, f32::INFINITY, BADGE_SIZE, true).1 + 21.6
}

/// The scores: a mark and its number each, IMDb out of ten and the others in percent (detail.ts `scoresHtml`).
/// `k` scales the marks (an episode's row draws them a little smaller). Returns where they end.
pub fn draw_scores(p: Painter, ratings: &[Rating], x: f32, cy: f32, size: i32, k: f32, measure: &dyn Measure) -> f32 {
    let mut x = x;
    for art in [&[RatingArt::Imdb][..], &[RatingArt::TomatoCertified, RatingArt::TomatoFresh, RatingArt::TomatoRotten],
        &[RatingArt::PopcornUpright, RatingArt::PopcornSpilled], &[RatingArt::Tmdb]] {
        let Some(r) = ratings.iter().find(|r| art.contains(&r.art)) else { continue };
        let logo = matches!(r.art, RatingArt::Imdb | RatingArt::Tmdb);
        let h = if logo { 21.6 } else { 25.9 } * k;
        plx_marks::draw(p, r.art, x, cy, h);
        x += plx_marks::width(r.art, h) + if logo { 6.5 } else { 7.6 };
        x += run(p, &score(r), x, cy - 20.0, 40.0, size, WHITE, true, measure) + 28.1;
    }
    x
}

fn score(r: &Rating) -> String {
    if r.art == RatingArt::Imdb { format!("{:.1}", r.value) } else { format!("{}%", (r.value * 10.0).round() as i64) }
}

/// Our logo sizing: contained in 576×162, on its foot.
fn logo_rung() -> LogoRung {
    LogoRung::Custom { area: 1.0e9, band_h: look::LOGO_H, w_max: look::LOGO_W, h_max: look::LOGO_H, fallback_sz: 76, descent_share: 1.0 }
}

impl Hero<'_> {
    pub fn rows(&self, measure: &dyn Measure) -> Rows {
        let lines = if self.summary.is_empty() { 0 } else { summary_view(self.summary, measure).line_count(look::TEXT_W) };
        rows(self.foot, lines, !self.ratings.is_empty(), self.links)
    }

    /// Everything above the buttons but the links. `focus` is how far the summary's focus is in.
    pub fn draw(&self, p: Painter, focus: f32, measure: &dyn Measure) {
        let at = self.rows(measure);
        let band = Rect::new(MARGIN_X, at.logo_foot - look::LOGO_H, look::TEXT_W, look::LOGO_H);
        draw_logo(p, self.sid, self.logo, self.title, logo_rung(), band, HAlign::Left, measure);

        let badges: f32 = self.badges.iter().map(|b| badge_w(b, measure) + 15.1).sum();
        let mut x = dotted(p, &self.line, at.line, LINE_H, LINE_SIZE, white(0.9), MARGIN_X + look::TEXT_W - badges, measure);
        for b in &self.badges {
            x += if b.ring && x > MARGIN_X { 8.6 } else { 15.1 };
            x += draw_badge(p, x, at.line + LINE_H * 0.5, b, measure);
        }
        draw_scores(p, self.ratings, MARGIN_X, at.scores + SCORES_H * 0.5, SCORE_SIZE, 1.0, measure);

        if !self.summary.is_empty() {
            if focus > 0.0 {
                p.rrect(at.summary, 13.0, 13.0, white(0.16 * focus));
                p.rring(Rect::new(at.summary.x - 3.8, at.summary.y - 3.8, at.summary.w + 7.6, at.summary.h + 7.6), 16.8, 3.8, white(focus));
            }
            let cap = (SUMMARY_LEAD - measure.cap_h(SUMMARY_SIZE)) * 0.5;
            summary_view(self.summary, measure).draw(p, Rect::new(MARGIN_X, at.summary.y + SUMMARY_PAD + cap, look::TEXT_W, 0.0));
        }

        dotted(p, &self.facts, at.facts, FACTS_H, FACTS_SIZE, white(0.85), MARGIN_X + look::TEXT_W, measure);
        let mut y = at.facts + (FACTS_H - measure.cap_h(FACTS_SIZE)) * 0.5;
        for line in &self.credits {
            y += TextView::new(line, FACTS_SIZE, white(0.9)).with_measure(measure).leading(CREDITS_LEAD).max_lines(2).h(HAlign::Right)
                .draw(p, Rect::new(SCR_W - MARGIN_X - CREDITS_W, y, CREDITS_W, 0.0));
        }
    }
}

/// A title's logo on the foot of `band`, or its name. A catalog title's logo is a link, which the logo store doesn't take.
#[allow(clippy::too_many_arguments)]
pub fn draw_logo(p: Painter, sid: u16, logo: &str, title: &str, rung: LogoRung, band: Rect, align: HAlign, measure: &dyn Measure) {
    if logo.starts_with("http") {
        let (tex, w, h) = plx_ui::widgets::resolve_tex_wh_on(sid, logo, 640, 240, 1);
        if tex != 0 && w > 0.0 && h > 0.0 {
            let (w, h) = plx_ui::hero_logo::fit(rung, w, h, band.w);
            return p.tex(tex, plx_ui::hero_logo::place(band, w, h, align), 0.0, WHITE);
        }
    }
    HeroLogo::new(sid, if logo.starts_with("http") { "" } else { logo }, title, rung).align(align).draw(p, band, measure);
}

/// The buttons' places: circles, and only the focused one is as wide as its words.
pub fn buttons<'a>(labels: impl Iterator<Item = &'a str>, focused: Option<usize>, x: f32, y: f32, measure: &dyn Measure) -> Vec<Rect> {
    let mut x = x;
    labels.enumerate().map(|(i, label)| {
        let w = if focused == Some(i) {
            30.2 + BTN_ICON + 15.1 + measure.fit_line_measured(label, f32::INFINITY, BTN_SIZE, false).1 + 36.7
        } else { BTN_H };
        let r = Rect::new(x, y, w, BTN_H);
        x += w + BTN_GAP;
        r
    }).collect()
}

/// One button in its place from [`buttons`]. `on` lights its mark (a watched title's check).
pub fn draw_button(p: Painter, r: Rect, icon: Icon, label: &str, focused: bool, on: bool, measure: &dyn Measure) {
    draw_button_with(p, r, label, focused, on, measure, |p, at, ink| icons::draw(p, icon, at, ink));
}

/// [`draw_button`] with a mark of the caller's own.
pub fn draw_button_with(p: Painter, r: Rect, label: &str, focused: bool, on: bool, measure: &dyn Measure, mark: impl Fn(Painter, Rect, [f32; 4])) {
    let cy = r.cy();
    let glyph = |x: f32| Rect::new(x, cy - BTN_ICON * 0.5, BTN_ICON, BTN_ICON);
    let r2 = BTN_H * 0.5;
    if focused {
        p.rrect(r, r2, r2, look::FOCUS_FILL);
        mark(p, glyph(r.x + 30.2), if on { look::AMBER } else { look::FOCUS_INK });
        run(p, label, r.x + 30.2 + BTN_ICON + 15.1, r.y, r.h, BTN_SIZE, look::FOCUS_INK, false, measure);
    } else {
        plx_ui::plx_widgets::glass(p, r, false);
        mark(p, glyph(r.cx() - BTN_ICON * 0.5), if on { look::AMBER } else { WHITE });
    }
}

/// "Activity by You and …" under the buttons (`.dt-act`): faces, then the words.
const ACT_H: f32 = 58.3;
const ACT_GAP: f32 = 23.8;
const ACT_FACE: f32 = 45.4;
const ACT_STEP: f32 = ACT_FACE - 10.8;
const ACT_SIZE: i32 = 25;

/// Its place; `buttons` is the row's top.
pub fn activity_rect(line: &str, faces: usize, buttons: f32, measure: &dyn Measure) -> Rect {
    let people = ACT_FACE + ACT_STEP * faces.saturating_sub(1) as f32;
    Rect::new(MARGIN_X, buttons + BTN_H + ACT_GAP, 8.6 + people + 13.0 + measure.fit_line_measured(line, f32::INFINITY, ACT_SIZE, false).1 + 23.8, ACT_H)
}

pub fn draw_activity(p: Painter, sid: u16, line: &str, faces: &[(String, String)], buttons: f32, focused: bool, measure: &dyn Measure) {
    let r = activity_rect(line, faces.len(), buttons, measure);
    if focused { p.rrect(r, ACT_H * 0.5, ACT_H * 0.5, look::FOCUS_FILL) }
    for (i, (name, picture)) in faces.iter().enumerate() {
        let face = Rect::new(r.x + 8.6 + ACT_STEP * i as f32, r.cy() - ACT_FACE * 0.5, ACT_FACE, ACT_FACE);
        let ring = Rect::new(face.x - 3.2, face.y - 3.2, face.w + 6.4, face.h + 6.4);
        p.rrect(ring, ring.w * 0.5, ring.w * 0.5, [0.0, 0.0, 0.0, 0.5]);
        plx_ui::plx_widgets::face(p, sid, name, picture, face, 22, measure);
    }
    let x = r.x + 8.6 + ACT_FACE + ACT_STEP * faces.len().saturating_sub(1) as f32 + 13.0;
    run(p, line, x, r.y, r.h, ACT_SIZE, if focused { look::FOCUS_INK } else { white(0.85) }, false, measure);
}

/// The links' places (`Go to Show`, `Go to Season`).
pub fn links<'a>(labels: impl Iterator<Item = &'a str>, y: f32, measure: &dyn Measure) -> Vec<Rect> {
    let mut x = MARGIN_X;
    labels.map(|label| {
        let w = 2.0 * LINK_PAD + LINK_ICON + LINK_ICON_GAP + measure.fit_line_measured(label, f32::INFINITY, LINK_SIZE, true).1;
        let r = Rect::new(x, y, w, LINK_H);
        x += w + LINK_GAP;
        r
    }).collect()
}

pub fn draw_link(p: Painter, r: Rect, icon: Icon, label: &str, focused: bool, measure: &dyn Measure) {
    let rad = LINK_H * 0.5;
    let ink = if focused { look::FOCUS_INK } else { WHITE };
    if focused {
        p.rrect(r, rad, rad, look::FOCUS_FILL);
    } else {
        plx_ui::plx_widgets::glass(p, r, false);
    }
    icons::draw(p, icon, Rect::new(r.x + LINK_PAD, r.cy() - LINK_ICON * 0.5, LINK_ICON, LINK_ICON), ink);
    run(p, label, r.x + LINK_PAD + LINK_ICON + LINK_ICON_GAP, r.y, r.h, LINK_SIZE, ink, true, measure);
}

/// The art behind the page: sharp under the hero's two shades, and blurred under a flat one once the page has left it
/// (`scrolled` 0..1).
pub fn draw_backdrop(p: Painter, sid: u16, path: &str, scrolled: f32) {
    let whole = |w: f32, h: f32| if w > 0.0 { Rect::FULL.cover(w, h) } else { Rect::FULL };
    if !path.is_empty() {
        if scrolled < 1.0 {
            let (tex, w, h) = plx_ui::widgets::resolve_tex_wh_on(sid, path, SCR_W as i32, SCR_H as i32, 0);
            if tex != 0 { p.tex(tex, whole(w, h), 0.0, WHITE); }
        }
        let (tex, w, h) = plx_ui::widgets::resolve_tex_wh_on(sid, &plx_ui::plx_look::backdrop::blurred(path, 40), 640, 360, 0);
        if tex != 0 && scrolled > 0.0 { p.tex(tex, whole(w, h), 0.0, white(scrolled)); }
    }
    let ink = |a: f32| [0.047, 0.039, 0.086, a * (1.0 - scrolled)];
    if scrolled < 1.0 {
        let (a, b, c) = (SCR_H * 0.38, SCR_H * 0.68, SCR_H);
        p.grad4(Rect::new(0.0, a, SCR_W, b - a), [ink(0.0), ink(0.0), ink(0.55), ink(0.55)]);
        p.grad4(Rect::new(0.0, b, SCR_W, c - b), [ink(0.55), ink(0.55), ink(0.92), ink(0.92)]);
        p.grad4(Rect::new(0.0, 0.0, SCR_W * 0.6, SCR_H), [ink(0.75), ink(0.0), ink(0.0), ink(0.75)]);
    }
    if scrolled > 0.0 {
        let flat = [0.110, 0.078, 0.165, 0.6 * scrolled];
        p.rect(Rect::FULL, 0.0, flat, flat, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_stand_on_the_buttons_and_an_absent_one_leaves_no_hole() {
        let full = rows(879.1, 3, true, true);
        assert!((full.buttons - 814.3).abs() < 0.01);
        assert!(full.logo_foot < full.line && full.line < full.scores && full.scores < full.summary.y);
        assert!(full.summary.y + full.summary.h < full.facts && full.facts < full.links && full.links < full.buttons);
        let plain = rows(879.1, 3, false, false);
        assert_eq!(plain.buttons, full.buttons);
        assert!((plain.facts - full.facts - (LINK_H + 23.8)).abs() < 0.01);
        assert!((plain.line - full.line - (LINK_H + 23.8) - (SCORES_H + 15.1)).abs() < 0.01);
    }

    #[test]
    fn scores_read_in_their_own_units() {
        let r = |art, value| Rating { art, value, critic: true };
        assert_eq!(score(&r(RatingArt::Imdb, 9.1)), "9.1");
        assert_eq!(score(&r(RatingArt::TomatoFresh, 9.1)), "91%");
        assert_eq!(score(&r(RatingArt::Tmdb, 6.8)), "68%");
    }
}
