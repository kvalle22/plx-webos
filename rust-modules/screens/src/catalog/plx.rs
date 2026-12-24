//! PlxTizen fork: **our title page for a title on no server** (plx-tizen `src/main.ts` `showCatalogue`): the hero of `plx_appkit::plx_hero`
//! with one button (the Watchlist's), "Watch from these locations" under it, then the cast (not clickable: a person's
//! page searches this server) and the information. The record, the press and the store stay the page's (`super`).
use super::*;
use plx_appkit::plx_hero::{self, Badge, Hero};
use plx_data::catalog::CatalogPage;
use plx_ui::plx_look::title as look;
use plx_ui::text_view::TextView;
use plx_ui::widgets::Art;
use plx_ui::Spring;
use look::words;

pub(super) const ON: bool = look::CATALOG;
/// Its one button is the Watchlist's, so Settings > Watchlist takes it away.
pub(super) fn button() -> bool { plx_ui::plx_look::watchlist() }
pub(super) const SUMMARY: u32 = 1;
const PLACE: u32 = 100;
const PERSON: u32 = 200;
const ABOUT: u32 = 300;

const X: f32 = plx_ui::consts::MARGIN_X;
const W: f32 = plx_ui::consts::SCR_W - 2.0 * X;
const PLACES_H: f32 = 118.8;
const PLACES_Y: f32 = look::HERO_FOOT - PLACES_H;
const PLACES_X: f32 = X + 268.8 + 38.4;
const PLACE_W: f32 = 384.0;
const PLACE_PITCH: f32 = PLACE_W + 30.7;
const FACE: f32 = 199.7;
const FACE_PITCH: f32 = 241.9;
const HEAD: f32 = 69.6;
const CAST_H: f32 = HEAD + FACE + 19.4 + 33.7 + 29.8;
const WHITE: [f32; 4] = [1.0; 4];

/// Where the viewer is on the page.
#[derive(Default)]
pub(super) struct Page {
    /// The About sheet is up.
    pub about: bool,
    /// The next frame puts the focus back on the button (the first Back).
    pub to_button: bool,
    /// The focus was seated once the page had something to seat it on.
    pub seated: bool,
    at: u32,
    place: usize,
    person: usize,
    scroll: Spring,
    places: Spring,
    people: Spring,
}

impl Page {
    pub fn scrolled(&self) -> bool { self.at >= PERSON }
    pub fn moving(&self) -> bool { [&self.scroll, &self.places, &self.people].iter().any(|s| s.vel.abs() > 0.01) }
}

/// A row's slide: it moves once the focus is past the first `lead` and stops when its end is on screen (`fit` cards).
fn slide(at: usize, lead: usize, n: usize, fit: usize) -> f32 { at.saturating_sub(lead).min(n.saturating_sub(fit)) as f32 }

fn line(p: Painter, text: &str, x: f32, y: f32, h: f32, size: i32, ink: [f32; 4], bold: bool, w: f32, measure: &dyn Measure) -> f32 {
    let (run, run_w) = measure.fit_line_measured(text, w, size, bold);
    p.text(run.as_ptr(), x, plx_gfx::text::text_vcenter_y(size, i32::from(bold), y + h * 0.5), size, ink, 0, i32::from(bold));
    run_w
}

impl CatalogScreen {
    fn page(&self) -> Option<&CatalogPage> {
        match &self.vm.load { Load::Loaded { more, .. } => Some(more), _ => None }
    }

    fn plx_hero(&self) -> Option<Hero<'_>> {
        let Load::Loaded { title, year, kind, summary, genres, release_date, more, .. } = &self.vm.load else { return None };
        let mut line: Vec<String> = genres.iter().take(4).cloned().collect();
        line.push(more.content_rating.clone());
        let released = release_date.as_deref().map(words::date).filter(|d| !d.is_empty())
            .unwrap_or_else(|| year.map(|y| y.to_string()).unwrap_or_default());
        let length = if *kind == Kind::Show {
            if more.facts.seasons > 0 { plx_os::i18n::msg::browse_detail_seasons(more.facts.seasons) } else { String::new() }
        } else if more.duration_ms > 0 { words::runtime(more.duration_ms) } else { String::new() };
        let mut credits = Vec::new();
        if !more.facts.directors.is_empty() { credits.push(words::directed_by(&more.facts.directors.join(", "))) }
        let stars: Vec<&str> = more.facts.cast.iter().take(3).map(|c| c.name.as_str()).collect();
        if !stars.is_empty() { credits.push(words::starring(&stars.join(", "))) }
        Some(Hero {
            sid: self.art_server.map_or(0, |s| s.raw()),
            logo: more.facts.logo.as_deref().unwrap_or_default(),
            title,
            line,
            badges: Vec::<Badge>::new(),
            ratings: &more.ratings,
            summary,
            facts: vec![released, length],
            credits,
            links: false,
            foot: PLACES_Y - 32.4 - look::ACTIVITY_H,
        })
    }

    fn button_label(&self) -> String {
        let label = if self.vm.membership == Membership::On { plx_os::i18n::msg::watchlist_action_remove_c() } else { plx_os::i18n::msg::watchlist_action_add_c() };
        label.to_string_lossy().into_owned()
    }

    fn people(&self) -> usize { self.page().map_or(0, |m| m.facts.cast.len()) }
    fn places(&self) -> usize { self.page().map_or(0, |m| m.facts.places.len()) }

    /// Every stop of the page, top to bottom.
    pub(super) fn plx_elems(&self) -> Vec<u32> {
        let Load::Loaded { summary, .. } = &self.vm.load else { return vec![PILL_ELEM] };
        let mut v = Vec::new();
        if !summary.is_empty() { v.push(SUMMARY) }
        if button() { v.push(PILL_ELEM) }
        v.extend((0..self.places() as u32).map(|i| PLACE + i));
        v.extend((0..self.people() as u32).map(|i| PERSON + i));
        v.push(ABOUT);
        v
    }

    pub(super) fn plx_step(&self, at: u32, dir: Dir) -> Option<u32> {
        let row = |elem: u32| match elem { e if e >= ABOUT => ABOUT, e if e >= PERSON => PERSON, e if e >= PLACE => PLACE, e => e };
        let elems = self.plx_elems();
        let i = elems.iter().position(|e| *e == at)?;
        match dir {
            Dir::Left => i.checked_sub(1).map(|j| elems[j]).filter(|e| at >= PLACE && row(*e) == row(at)),
            Dir::Right => elems.get(i + 1).copied().filter(|e| at >= PLACE && row(*e) == row(at)),
            Dir::Up | Dir::Down => {
                let mut rows: Vec<u32> = elems.iter().map(|e| row(*e)).collect();
                rows.dedup();
                let r = rows.iter().position(|e| *e == row(at))?;
                let to = *rows.get(if dir == Dir::Up { r.checked_sub(1)? } else { r + 1 })?;
                Some(match to { PLACE => PLACE + self.plx.place as u32, PERSON => PERSON + self.plx.person as u32, e => e })
            }
        }
    }

    pub(super) fn plx_focused(&mut self, elem: u32) {
        self.plx.at = elem;
        self.plx.to_button = false;
        match elem {
            e if (PLACE..PERSON).contains(&e) => self.plx.place = (e - PLACE) as usize,
            e if (PERSON..ABOUT).contains(&e) => self.plx.person = (e - PERSON) as usize,
            _ => {}
        }
    }

    fn cast_y(&self) -> f32 { look::SECTIONS_TOP }
    fn about_y(&self) -> f32 { look::SECTIONS_TOP + if self.people() > 0 { CAST_H + 64.8 } else { 0.0 } }

    pub(super) fn plx_tick(&mut self, t: Tick) {
        let to = match self.plx.at {
            ABOUT => self.about_y() - look::SECTION_AT,
            e if e >= PERSON => self.cast_y() - look::SECTION_AT,
            _ => 0.0,
        };
        let (places, people) = (slide(self.plx.place, 2, self.places(), 3) * PLACE_PITCH, slide(self.plx.person, 5, self.people(), 7) * FACE_PITCH);
        let dt = t.dt();
        for (s, to) in [(&mut self.plx.scroll, to), (&mut self.plx.places, places), (&mut self.plx.people, people)] {
            s.step(to, plx_ui::consts::K_SCROLL, dt);
        }
    }

    pub(super) fn plx_place(&self, elem: u32, focused: bool, measure: &dyn Measure) -> Option<Rect> {
        let hero = self.plx_hero()?;
        let up = |r: Rect| Rect::new(r.x, r.y - self.plx.scroll.pos, r.w, r.h);
        Some(up(match elem {
            SUMMARY => hero.rows(measure).summary,
            PILL_ELEM => *plx_hero::buttons([self.button_label().as_str()].into_iter(), focused.then_some(0), X, hero.rows(measure).buttons, measure).first()?,
            ABOUT => Rect::new(X, self.about_y() + 75.6, 520.0, 300.0),
            e if e >= PERSON => Rect::new(X + (e - PERSON) as f32 * FACE_PITCH - self.plx.people.pos, self.cast_y() + HEAD, FACE, FACE),
            e => Rect::new(PLACES_X + (e - PLACE) as f32 * PLACE_PITCH - self.plx.places.pos, PLACES_Y, PLACE_W, PLACES_H),
        }))
    }

    pub(super) fn plx_name(&self, elem: u32) -> Option<(A11yPath, String)> {
        let m = self.page()?;
        let path = A11yPath::new();
        Some(match elem {
            SUMMARY => (path.name("summary"), String::new()),
            PILL_ELEM => (path.name("primary"), self.button_label()),
            ABOUT => (path.name("about"), String::new()),
            e if e >= PERSON => { let i = (e - PERSON) as usize; (path.name("cast").index(i), m.facts.cast.get(i)?.name.clone()) }
            e => { let i = (e - PLACE) as usize; (path.name("place").index(i), m.facts.places.get(i)?.name.clone()) }
        })
    }

    pub(super) fn plx_draw<H: ContentLike>(&self, f: &mut DrawFrame<'_, '_, H>, p: Painter) {
        let (Some(m), Some(hero)) = (self.page(), self.plx_hero()) else { return };
        let measure = f.measure;
        let focus = f.cx.focus.current.filter(|k| k.entry == self.entry).map(|k| k.elem);
        let scroll = self.plx.scroll.pos;
        let scrolled = (scroll / (look::SECTIONS_TOP - look::SECTION_AT)).clamp(0.0, 1.0);
        let sid = self.art_server.map_or(0, |s| s.raw());
        let Load::Loaded { art_url, .. } = &self.vm.load else { return };
        plx_gfx::gfx::frame_clear(theme::CLEAR_RGB.0, theme::CLEAR_RGB.1, theme::CLEAR_RGB.2);
        plx_hero::draw_backdrop(p, sid, if self.art_server.is_some() { m.facts.art.as_deref().unwrap_or(art_url) } else { "" }, scrolled);

        let at_hero = p.translate(0.0, -scroll).alpha(1.0 - (scroll / 400.0).min(1.0));
        if scrolled < 1.0 {
            hero.draw(at_hero, f32::from(focus == Some(SUMMARY)), measure);
            let label = self.button_label();
            let on = focus == Some(PILL_ELEM);
            if let Some(r) = plx_hero::buttons([label.as_str()].into_iter(), on.then_some(0), X, hero.rows(measure).buttons, measure).first().filter(|_| button()) {
                plx_hero::draw_button(at_hero, *r, pill_face(self.vm.membership).icon, &label, on, false, measure);
            }
            self.draw_places(at_hero, m, sid, focus, measure);
        }
        if scrolled > 0.0 {
            let rung = LogoRung::Custom { area: 1.0e9, band_h: 64.8, w_max: 384.0, h_max: 64.8, fallback_sz: 32, descent_share: 1.0 };
            plx_hero::draw_logo(p.alpha(scrolled), sid, hero.logo, hero.title, rung, Rect::new(X, 37.8, W, 64.8), HAlign::Center, measure);
        }
        self.draw_cast(p, m, sid, focus, measure);
        self.draw_information(p, m, measure);
        if f.records_stops() {
            for elem in self.plx_elems() {
                let Some(rect) = self.plx_place(elem, focus == Some(elem), measure) else { continue };
                f.stop(p, Stop { key: FocusKey { entry: self.entry, elem }, rect, rest_rect: rect, clip: Rect::FULL, hover: Hover::Focus, activate: Activate::Press });
            }
        }
        if self.plx.about { self.draw_about(p, measure) }
    }

    fn draw_places(&self, p: Painter, m: &CatalogPage, sid: u16, focus: Option<u32>, measure: &dyn Measure) {
        let title = TextView::new(words::locations(), 35, WHITE).bold().with_measure(measure).leading(41.5).max_lines(3);
        let h = title.measure_h(268.8);
        title.draw(p, Rect::new(X, PLACES_Y + (PLACES_H - h) * 0.5 + 8.0, 268.8, 0.0));
        if m.facts.places.is_empty() {
            let r = Rect::new(PLACES_X, PLACES_Y, 576.0, PLACES_H);
            p.rrect(r, 15.1, 15.1, [1.0, 1.0, 1.0, 0.08]);
            let text = TextView::new(words::no_locations(), 24, [1.0, 1.0, 1.0, 0.8]).with_measure(measure).leading(29.0).max_lines(3);
            let h = text.measure_h(r.w - 61.4);
            text.draw(p, Rect::new(r.x + 30.7, r.cy() - h * 0.5 + 6.0, r.w - 61.4, 0.0));
            return;
        }
        for (i, place) in m.facts.places.iter().enumerate() {
            let r = Rect::new(PLACES_X + i as f32 * PLACE_PITCH - self.plx.places.pos, PLACES_Y, PLACE_W, PLACES_H);
            // the row is cut at the heading and at the page's margin: a card on its way past an edge fades with it
            let inside = ((r.x - PLACES_X + PLACE_PITCH) / PLACE_PITCH).min((X + W + PLACE_PITCH - r.x - r.w) / PLACE_PITCH).clamp(0.0, 1.0);
            if inside <= 0.01 { continue }
            let p = p.alpha(inside);
            let on = focus == Some(PLACE + i as u32);
            let ink = if on { look::FOCUS_INK } else { WHITE };
            p.rrect(r, 15.1, 15.1, if on { look::FOCUS_FILL } else { [1.0, 1.0, 1.0, 0.08] });
            let icon = Rect::new(r.x + 30.7, r.cy() - 37.8, 75.6, 75.6);
            let tex = if place.icon.is_empty() || self.art_server.is_none() { 0 } else { plx_ui::widgets::resolve_tex_wh_on(sid, &place.icon, 152, 152, 1).0 };
            if tex != 0 {
                p.tex(tex, icon, 10.8, WHITE);
            } else {
                p.rrect(icon, 10.8, 10.8, look::AMBER);
                let first: String = place.name.chars().take(1).collect();
                let w = measure.width_str(&first, 37, true);
                line(p, &first, icon.cx() - w * 0.5, icon.y, icon.h, 37, look::FOCUS_INK, true, 80.0, measure);
            }
            let (x, w) = (icon.x + icon.w + 26.9, r.x + r.w - 30.7 - (icon.x + icon.w + 26.9));
            let sub = [words::offer(&place.offer), &place.price].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            line(p, &place.name, x, r.cy() - 31.0, 31.0, 26, ink, true, w, measure);
            line(p.alpha(0.75), &sub, x, r.cy(), 28.0, 23, ink, false, w, measure);
        }
    }

    fn draw_cast(&self, p: Painter, m: &CatalogPage, sid: u16, focus: Option<u32>, measure: &dyn Measure) {
        let top = self.cast_y() - self.plx.scroll.pos;
        let foot = top + CAST_H;
        if m.facts.cast.is_empty() || top > plx_ui::consts::SCR_H || foot <= 108.0 { return }
        let p = p.alpha(((foot - 108.0) / 240.0).min(1.0));
        line(p, plx_os::i18n::msg::browse_detail_cast(), X, top, 41.5, 35, WHITE, true, W, measure);
        for (i, c) in m.facts.cast.iter().enumerate() {
            let on = focus == Some(PERSON + i as u32);
            let r = Rect::new(X + i as f32 * FACE_PITCH - self.plx.people.pos, top + HEAD, FACE, FACE);
            if r.x > plx_ui::consts::SCR_W || r.x + r.w < 0.0 { continue }
            let r = if on { r.scaled(1.06) } else { r };
            plx_ui::widgets::card(p, r, Art::Person { sid, key: &c.thumb, res: (300, 300) }, r.w * 0.5, false, 1.0, 0.0);
            if on { p.rring(r, r.w * 0.5, 5.4, WHITE) }
            let mut y = r.y + r.h + 19.4;
            for (text, size, ink) in [(&c.name, 28, WHITE), (&c.role, 25, [1.0, 1.0, 1.0, 0.75])] {
                let h = size as f32 * 1.2;
                let (run, w) = measure.fit_line_measured(text, FACE, size, false);
                p.text(run.as_ptr(), r.cx() - w * 0.5, plx_gfx::text::text_vcenter_y(size, 0, y + h * 0.5), size, ink, 0, 0);
                y += h;
            }
        }
    }

    fn draw_information(&self, p: Painter, m: &CatalogPage, measure: &dyn Measure) {
        use plx_os::i18n::msg;
        let Load::Loaded { release_date, year, .. } = &self.vm.load else { return };
        let mut y = self.about_y() + 75.6 - self.plx.scroll.pos;
        if y > plx_ui::consts::SCR_H { return }
        let released = release_date.as_deref().map(words::date).filter(|d| !d.is_empty()).unwrap_or_else(|| year.map(|y| y.to_string()).unwrap_or_default());
        line(p, msg::browse_detail_information(), X, y, 41.5, 35, WHITE, true, W, measure);
        y += 41.5 + 32.4;
        let runtime = if m.duration_ms > 0 { words::runtime(m.duration_ms) } else { String::new() };
        for (key, value) in [(msg::browse_detail_released(), released), (msg::browse_detail_runtime(), runtime),
            (msg::browse_detail_rated(), m.content_rating.clone()), (msg::browse_detail_origins(), m.facts.countries.join(", "))] {
            if value.is_empty() { continue }
            line(p, key, X, y, 29.8, 25, [0.788, 0.812, 0.961, 1.0], false, W, measure);
            line(p, &value, X, y + 29.8, 35.0, 29, WHITE, true, W, measure);
            y += 29.8 + 35.0 + 28.1;
        }
    }

    /// The whole summary and the tagline (`.dt-modal.about`).
    fn draw_about(&self, p: Painter, measure: &dyn Measure) {
        let Load::Loaded { summary, more, .. } = &self.vm.load else { return };
        let dim = [0.039, 0.031, 0.078, 0.55];
        p.rect(Rect::FULL, 0.0, dim, dim, 0.0);
        let (w, pad) = (1190.4, 36.7);
        // ponytail: fifteen lines and no scrolling; Plex's own summaries of these titles are far shorter
        let text = TextView::new(summary, 29, WHITE).with_measure(measure).leading(42.3).max_lines(15);
        let tag = TextView::new(&more.facts.tagline, 26, [1.0, 1.0, 1.0, 0.85]).with_measure(measure).leading(34.0).max_lines(3);
        let text_h = text.measure_h(w - 2.0 * pad);
        let tag_h = if more.facts.tagline.is_empty() { 0.0 } else { 25.9 + tag.measure_h(w - 2.0 * pad) };
        let h = pad + 30.0 + 24.0 + text_h + tag_h + 21.6 + 36.0 + pad;
        let r = Rect::new((plx_ui::consts::SCR_W - w) * 0.5, (plx_ui::consts::SCR_H - h) * 0.5, w, h);
        p.shadow(r, 25.9, 64.8, 21.6, [0.0, 0.0, 0.0, 0.5]);
        p.rrect(r, 25.9, 25.9, [0.16, 0.15, 0.21, 1.0]);
        line(p, plx_os::i18n::msg::browse_detail_about_heading(), r.x + pad, r.y + pad, 30.0, 25, [1.0, 1.0, 1.0, 0.85], true, w, measure);
        let y = r.y + pad + 54.0;
        text.draw(p, Rect::new(r.x + pad, y, w - 2.0 * pad, 0.0));
        if tag_h > 0.0 { tag.draw(p, Rect::new(r.x + pad, y + text_h + 25.9, w - 2.0 * pad, 0.0)); }
        let hint = plx_ui::widgets::KeyHint::translated(plx_os::i18n::msg::widgets_hint_return("\u{fffc}"), c"BACK");
        hint.draw(p, r.x + w - pad - hint.width(measure), r.y + h - pad - 18.0, measure);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plx_plex::plex::watchlist::{CatalogCredit, CatalogPlace};

    fn page() -> CatalogScreen {
        let mut more = CatalogPage::default();
        more.facts.places = vec![CatalogPlace::default(); 2];
        more.facts.cast = vec![CatalogCredit::default(); 3];
        let mut s = CatalogScreen::new(EntryId(1), [0; 12]);
        s.input(CatalogViewModel { load: Load::Loaded { title: "T".into(), year: None, kind: Kind::Movie, summary: "S".into(), genres: vec![],
            art_url: String::new(), release_date: None, status: Status::None, more: Box::new(more) }, membership: Membership::Off });
        s
    }

    #[test]
    fn down_walks_the_rows_and_a_row_keeps_its_place() {
        let mut s = page();
        assert_eq!(s.plx_step(SUMMARY, Dir::Down), Some(PILL_ELEM));
        assert_eq!(s.plx_step(PILL_ELEM, Dir::Right), None);
        assert_eq!(s.plx_step(PILL_ELEM, Dir::Down), Some(PLACE));
        assert_eq!(s.plx_step(PLACE + 1, Dir::Right), None);
        s.plx_focused(PLACE + 1);
        assert_eq!(s.plx_step(PERSON, Dir::Up), Some(PLACE + 1));
        assert_eq!(s.plx_step(PERSON + 2, Dir::Down), Some(ABOUT));
        assert_eq!(s.plx_step(ABOUT, Dir::Down), None);
    }

    #[test]
    fn a_row_slides_past_its_lead_and_stops_at_its_end() {
        assert_eq!([0, 5, 6, 12, 19].map(|i| slide(i, 5, 20, 7)), [0.0, 0.0, 1.0, 7.0, 13.0]);
        assert_eq!(slide(3, 2, 3, 3), 0.0);
    }
}
