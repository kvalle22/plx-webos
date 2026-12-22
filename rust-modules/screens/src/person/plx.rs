//! PlxTizen's person page (plx-tizen docs/LG-WORKERS.md C4, `src/ui/person.ts`): who it is on the left, their whole
//! filmography on the right in small tiles, and the switch that keeps only what the server has. The biography stays
//! in Płyń's own panel, behind its pill.
use super::*;
use plx_ui::plx_look::find::{self, words};
use plx_ui::plx_widgets::{small_tile, Pill, PILL_H};

/// The rows' left edge, and where they are cut.
pub(super) const RIGHT_X: f32 = 729.6;
const CUT_X: f32 = 710.0;
/// The first row's title: under the switch, or alone.
const TOP_SWITCH: f32 = 237.6;
const TOP_BARE: f32 = 162.0;
const SWITCH_Y: f32 = 151.2;
const SWITCH_GAP: f32 = 26.9;
const LEFT_W: f32 = 537.6;
const PHOTO: Rect = Rect { x: MARGIN_X, y: 162.0, w: 259.2, h: 259.2 };
const NAME: (i32, f32) = (48, 55.0);
const NAME_Y: f32 = PHOTO.y + PHOTO.h + 32.4;
/// How long the page waits for the half of the answer that is late (the server's titles, or Plex's list) before it
/// shows the other alone.
const PATIENCE_S: f32 = 6.0;

pub(super) static STYLE: RowStyle = RowStyle { margin_x: RIGHT_X, ..RowStyle::PLX_SMALL };

/// The page's own elements: the switch's two pills, and the biography's.
pub(super) const ALL: u32 = 4;
pub(super) const ONLY: u32 = 5;
pub(super) const BIO: u32 = 6;

#[derive(Default)]
pub(super) struct State {
    all: [Vec<PmsMovie>; NSHELF],
    /// What the switch leaves of `all`.
    pub(super) rows: [Vec<PmsMovie>; NSHELF],
    /// The rows are Plex's whole filmography, not only the server's titles.
    pub(super) everywhere: bool,
    /// There is an answer to draw.
    pub(super) ready: bool,
    waited: f32,
    /// The page has put the focus on its first title.
    pub(super) seated: bool,
    /// The switch was just used: the rows are entered at their first title.
    pub(super) changed: bool,
    server: String,
    life: String,
    bio_y: f32,
}

impl State {
    pub(super) fn top(&self) -> f32 { if self.everywhere { TOP_SWITCH } else { TOP_BARE } }

    /// The store's person changed.
    pub(super) fn update(&mut self, p: &Person) {
        self.ready |= p.landed && (p.credited || p.guid.is_empty());
        let credits = plx_data::person::catalogue(p);
        self.everywhere = credits.iter().any(|row| !row.is_empty());
        self.all = if self.everywhere { credits } else { std::array::from_fn(|k| p.shelf(k).to_vec()) };
        self.filter();
    }

    pub(super) fn filter(&mut self) {
        let only = self.everywhere && find::cast_on_server();
        self.rows = std::array::from_fn(|k| self.all[k].iter().filter(|m| !only || here(m)).cloned().collect());
    }

    /// Waiting ends with the answers, or with patience. Answers whether it just did.
    pub(super) fn wait(&mut self, p: &Person, dt: f32) -> bool {
        if self.ready { return false; }
        self.waited += dt;
        self.ready = self.waited > PATIENCE_S && (p.landed || p.credited);
        self.ready
    }

    fn count(&self) -> usize { self.rows.iter().map(Vec::len).sum() }

    fn name<'a>(p: &'a Person, measure: &'a dyn Measure) -> TextView<'a> {
        TextView::new(&p.name, NAME.0, theme::TEXT_PRIMARY).bold().with_measure(measure).leading(NAME.1).max_lines(3)
    }

    /// Lay the left column out again: the lines, and where the biography's pill stands under them.
    pub(super) fn measure<H: PersonLike>(&mut self, p: &Person, cx: &Cx<'_, H>) {
        self.server = plx_plex::plex::server_facts(p.sid).map_or_else(String::new, |facts| facts.name.clone());
        self.life = life(&p.born, &p.died, H::today(cx)).unwrap_or_default();
        self.bio_y = self.count_y(p, cx.measure) + 34.0 + 27.0;
    }

    fn life_y(&self, p: &Person, measure: &dyn Measure) -> f32 { NAME_Y + Self::name(p, measure).measure_h(LEFT_W) + 10.8 }
    fn count_y(&self, p: &Person, measure: &dyn Measure) -> f32 {
        self.life_y(p, measure) + if self.life.is_empty() { 0.0 } else { 33.0 + 10.8 }
    }

    pub(super) fn pill(&self, elem: u32, measure: &dyn Measure) -> Rect {
        let w = |label: &str| Pill { label, value: None, icon: None }.width(measure);
        match elem {
            ALL => Rect::new(RIGHT_X, SWITCH_Y, w(words::all_titles()), PILL_H),
            ONLY => Rect::new(RIGHT_X + w(words::all_titles()) + SWITCH_GAP, SWITCH_Y, w(&words::only_on(&self.server)), PILL_H),
            _ => Rect::new(MARGIN_X, self.bio_y, w(words::biography()), PILL_H),
        }
    }

    /// Everything that does not scroll: the left column, the switch, and the line that stands in for empty rows.
    pub(super) fn draw(&self, p: Painter, person: &Person, focus: Option<u32>, measure: &dyn Measure) {
        let art = Art::Person { sid: person.sid.raw(), key: &person.thumb, res: PORTRAIT_RES };
        plx_ui::widgets::card(p, PHOTO, art, PHOTO.w * 0.5, false, 1.0, 0.0);
        Self::name(person, measure).draw(p, Rect::new(MARGIN_X, NAME_Y, LEFT_W, 0.0));
        let line = |words: &str, y: f32, size, alpha| {
            let (run, _) = measure.fit_line_measured(words, LEFT_W, size, false);
            p.text(run.as_ptr(), MARGIN_X, y, size, [1.0, 1.0, 1.0, alpha], 0, 0);
        };
        if !self.life.is_empty() { line(&self.life, self.life_y(person, measure), 26, 0.85); }
        if self.ready {
            let n = self.count();
            line(&if self.everywhere { words::titles(n) } else { words::in_library(n) }, self.count_y(person, measure), 27, 0.75);
        }
        let pill = |elem, label: &str, on| {
            let r = self.pill(elem, measure);
            Pill { label, value: None, icon: None }.draw(p, r.x, r.y, focus == Some(elem), on, measure);
        };
        if self.offers_bio(person) { pill(BIO, words::biography(), false); }
        if self.everywhere && self.ready {
            let only = find::cast_on_server();
            pill(ALL, words::all_titles(), !only);
            pill(ONLY, &words::only_on(&self.server), only);
        }
        if self.count() == 0 || !self.ready {
            let words = if !self.ready { words::loading().to_owned() }
                else if self.everywhere { words::nothing_on(&person.name, &self.server) }
                else { words::nothing_else(&person.name) };
            let (run, _) = measure.fit_line_measured(&words, SCR_W - RIGHT_X - MARGIN_X, 30, false);
            p.text(run.as_ptr(), RIGHT_X, self.top() + 20.0, 30, [1.0, 1.0, 1.0, 0.7], 0, 0);
        }
    }

    pub(super) fn offers_bio(&self, p: &Person) -> bool { self.ready && !p.bio.is_empty() }

    /// The rows' window.
    pub(super) fn cut(&self) -> Rect { Rect::new(CUT_X, self.top() - 4.0, SCR_W - CUT_X, SCR_H - self.top() + 4.0) }

    pub(super) fn overlay(&self, p: Painter, m: &PmsMovie, tile: &plx_ui::cards::Tile, measure: &dyn Measure) {
        let r = tile.rect;
        if m.thumb.is_empty() {
            let (run, w) = measure.fit_line_measured(words::no_image(), r.w / tile.scale - 12.0, 21, false);
            p.text(run.as_ptr(), r.cx() - w * 0.5, r.cy() - 13.0, 21, [1.0, 1.0, 1.0, 0.55], 0, 0);
        }
        if self.everywhere && here(m) {
            let s = tile.scale;
            let disc = Rect::new(r.x + 8.6 * s, r.y + 8.6 * s, 36.7 * s, 36.7 * s);
            p.rrect(disc, disc.w * 0.5, disc.w * 0.5, theme::RESUME_FILL);
            plx_ui::icons::draw(p, plx_ui::icons::Icon::Play, disc.scaled(0.62), [0.067, 0.067, 0.067, 1.0]);
        }
        let year = if m.year > 0 { m.year.to_string() } else { String::new() };
        small_tile(p, tile, &m.title, &year, measure);
    }
}

pub(super) fn row_name(kind: usize) -> &'static std::ffi::CStr {
    if kind == 0 { plx_os::i18n::msg::browse_kind_movies_c() } else { plx_os::i18n::msg::browse_kind_tv_shows_c() }
}

/// Is the title on a server of ours (its key a ratingKey, not a catalogue guid)?
fn here(m: &PmsMovie) -> bool { !m.rk.starts_with("plex://") }

/// "Born 24 Nov 1978 (age 47)" / "Died 3 Jan 2020 (aged 71)"; `None` without a birth date.
fn life(born: &str, died: &str, today: Option<[i32; 3]>) -> Option<String> {
    let ymd = |s: &str| -> Option<[i32; 3]> {
        let mut part = s.get(..10)?.split('-').map(|n| n.parse().ok());
        Some([part.next()??, part.next()??, part.next()??])
    };
    let from = ymd(born)?;
    let years = |to: [i32; 3]| to[0] - from[0] - i32::from([to[1], to[2]] < [from[1], from[2]]);
    let date = |s: &str| plx_ui::fmt::pretty_date_medium(s.get(..10).unwrap_or(""), 0);
    Some(match ymd(died) {
        Some(to) => words::died(&date(died), years(to)),
        None => words::born(&date(born), today.map(years)),
    })
}

#[cfg(test)]
mod tests {
    use super::life;

    #[test]
    fn an_age_counts_the_birthdays_that_have_passed() {
        let age = |born, today| life(born, "", Some(today)).unwrap();
        assert!(age("1996-01-03", [2026, 12, 21]).ends_with("(age 30)"));
        assert!(age("1996-12-22", [2026, 12, 21]).ends_with("(age 29)"));
        assert!(life("1920-02-01", "2017-06-02T00:00", None).unwrap().ends_with("(aged 97)"));
        assert_eq!(life("", "2017-06-02", None), None);
        assert!(!life("1996-01-03", "", None).unwrap().contains('('));
    }
}
