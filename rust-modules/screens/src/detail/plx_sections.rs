//! PlxTizen fork: **the sections under our hero** (plx-tizen `src/ui/detail.ts`, style.css `.dt-section` and what is in it):
//! Seasons, Cast & Crew, Trailers & Extras, Related, and the Information columns. Their cards are the page's shelves
//! (`super::cards`); what is ours is their sizes, the words under every one of them, and the columns.
use super::*;
use plx_data::pms::PmsMovie;
use plx_machine::machine::Measure;
use plx_ui::cards::{RowStyle, Tile};
use plx_ui::label::HAlign;
use plx_ui::text_view::TextView;

/// From a section's top to its cards: the title's line and the air under it.
pub(super) const HEAD: f32 = 69.6;
/// Between two sections.
pub(super) const GAP: f32 = 64.8;
/// Headshots on the row: the first twenty of the cast, no crew.
const CAST_MAX: usize = 20;
const TITLE_SIZE: i32 = 35;
const COLUMNS_AIR: f32 = 75.6;
const KEY_INK: [f32; 4] = [0.788, 0.812, 0.961, 1.0];

const RING: plx_ui::cards::Rim = plx_ui::cards::Rim { width: 4.9, ink: [1.0; 4] };
const POSTER: RowStyle = RowStyle { gap: 30.3, radius: 10.8, focus_scale: 1.07, ..RowStyle::HOME };
const SEASON: RowStyle = RowStyle { focus_scale: 1.06, rim: Some(RING), ..POSTER };
const EXTRA: RowStyle = RowStyle { w: 403.2, h: 226.6, gap: 30.7, ..SEASON };
const CAST: RowStyle = RowStyle { w: 199.7, h: 199.7, gap: 42.2, radius: 99.8, focus_scale: 1.06, rim: Some(RING), ..RowStyle::CAST };

pub(super) const fn style(which: cards::Which) -> &'static RowStyle {
    match which {
        cards::Which::Related | cards::Which::Collection => &POSTER,
        cards::Which::Season => &SEASON,
        cards::Which::Extras => &EXTRA,
        cards::Which::Cast => &CAST,
    }
}

pub(super) fn cast_len(d: &Detail) -> usize { d.cast.len().min(CAST_MAX) }

/// Our sections of `d`, in our order.
pub(super) fn order(d: &Detail) -> impl Iterator<Item = section::SectionId> + '_ {
    use section::SectionId as Id;
    [
        (Id::Season, d.is_show && !d.seasons.is_empty()),
        (Id::Cast, cast_len(d) > 0),
        (Id::Extras, !d.extras.is_empty()),
        (Id::Related, !d.related.is_empty()),
        (Id::About, true),
    ].into_iter().filter_map(|(id, on)| on.then_some(id))
}

pub(super) fn block_h(section: i32) -> f32 {
    use section::SectionId as Id;
    match section {
        s if s == Id::Season.raw() => HEAD + SEASON.h + 15.1 + 32.4 + 28.6,
        s if s == Id::Cast.raw() => HEAD + CAST.h + 19.4 + 33.7 + 29.8,
        s if s == Id::Extras.raw() => HEAD + EXTRA.h + 15.1 + 32.4,
        s if s == Id::Related.raw() => HEAD + POSTER.h,
        _ => 760.0, // the columns: the page's end
    }
}

pub(super) fn draw_title(p: Painter, top: f32, title: &str, measure: &dyn Measure) {
    line(p, title, plx_ui::consts::MARGIN_X, top, 41.5, TITLE_SIZE, theme::TEXT_PRIMARY, true, measure);
}

/// One run in the line box `[y, y + h]`.
#[allow(clippy::too_many_arguments)]
pub(super) fn line(p: Painter, text: &str, x: f32, y: f32, h: f32, size: i32, ink: [f32; 4], bold: bool, measure: &dyn Measure) -> f32 {
    let (text, w) = measure.fit_line_measured(text, f32::INFINITY, size, bold);
    p.text(text.as_ptr(), x, plx_gfx::text::text_vcenter_y(size, i32::from(bold), y + h * 0.5), size, ink, 0, i32::from(bold));
    w
}

/// The seasons as catalog rows, for their posters, checks and bars.
pub(super) fn season_items(d: &Detail) -> Vec<PmsMovie> {
    d.seasons.iter().map(|s| PmsMovie {
        sid: d.sid, rk: s.rk.clone(), show_rk: d.rk.clone(), kind: plx_data::pms::KIND_SEASON,
        title: plx_ui::fmt::season_identity(s.index, &s.title), show_title: d.title.clone(),
        thumb: if s.rk.is_empty() { String::new() } else { format!("/library/metadata/{}/thumb", s.rk) },
        season_index: s.index as _, watched: s.watched(), unwatched: s.viewed_leaf_count == 0, ..Default::default()
    }).collect()
}

/// `10 episodes`, `4 of 10 watched`.
fn episodes_line(s: &plx_data::metadata::Season) -> String {
    if s.viewed_leaf_count > 0 && s.viewed_leaf_count < s.leaf_count { look::words::watched_of(s.viewed_leaf_count, s.leaf_count) }
    else { plx_os::i18n::msg::browse_detail_episodes(s.leaf_count) }
}

/// How much of season `i` is watched, while it is neither all nor none.
pub(super) fn season_progress(d: &Detail, i: usize) -> Option<f32> {
    let s = d.seasons.get(i)?;
    (s.viewed_leaf_count > 0 && s.viewed_leaf_count < s.leaf_count).then(|| s.viewed_leaf_count as f32 / s.leaf_count as f32)
}

/// The words under card `i`, focused or not.
pub(super) fn draw_under(p: Painter, which: cards::Which, d: &Detail, i: usize, tile: &Tile, measure: &dyn Measure) {
    let (first, second, drop, centred): (&str, String, f32, bool) = match which {
        cards::Which::Season => {
            let Some(s) = d.seasons.get(i) else { return };
            let title = plx_ui::fmt::season_identity(s.index, &s.title);
            // the focused tile's ring covers its bar: again, inside the ring
            if let Some(done) = season_progress(d, i).filter(|_| tile.focused) {
                let bar = Rect::new(tile.rect.x + 4.9, tile.rect.y + tile.rect.h - 12.5, tile.rect.w - 9.8, 7.6);
                p.rect(bar, 0.0, [0.0, 0.0, 0.0, 0.55], [0.0, 0.0, 0.0, 0.55], 0.0);
                p.rect(Rect::new(bar.x, bar.y, bar.w * done, bar.h), 0.0, theme::RESUME_FILL, theme::RESUME_FILL, 0.0);
            }
            return under(p, tile, 15.1, &title, 27, &episodes_line(s), 24, false, measure);
        }
        cards::Which::Extras => (d.extras.get(i).map_or("", |e| e.title.as_str()), String::new(), 15.1, false),
        cards::Which::Cast => match d.credit(i) {
            Some(c) => (c.tag.as_str(), d.credit_role(i).unwrap_or_default().to_owned(), 19.4, true),
            None => return,
        },
        cards::Which::Related | cards::Which::Collection => return,
    };
    under(p, tile, drop, first, if centred { 28 } else { 27 }, &second, 25, centred, measure);
}

#[allow(clippy::too_many_arguments)]
fn under(p: Painter, tile: &Tile, drop: f32, first: &str, size: i32, second: &str, second_size: i32, centred: bool, measure: &dyn Measure) {
    let (x, w) = (tile.rect.x, tile.rect.w);
    let mut y = tile.rect.y + tile.rect.h + drop;
    for (text, size, ink, bold) in [(first, size, theme::TEXT_PRIMARY, false), (second, second_size, [1.0, 1.0, 1.0, 0.75], false)] {
        let h = size as f32 * 1.2;
        if !text.is_empty() {
            let (run, run_w) = measure.fit_line_measured(text, w, size, bold);
            let x = if centred { x + (w - run_w) * 0.5 } else { x };
            p.text(run.as_ptr(), x, plx_gfx::text::text_vcenter_y(size, i32::from(bold), y + h * 0.5), size, ink, 0, i32::from(bold));
        }
        y += h;
    }
}

/// The MORE that opens the Track information sheet, in the Languages column.
fn more_rect(d: &Detail, top: f32, measure: &dyn Measure) -> Rect {
    let rows = languages(d).len() as f32;
    let w = measure.fit_line_measured(more_word(), f32::INFINITY, 25, true).1 + 30.2;
    Rect::new(column_x(1, columns(d)), top + COLUMNS_AIR + 41.5 + 32.4 + rows * (29.8 + 35.0 + 28.1), w, 43.0)
}

fn more_word() -> &'static str { plx_ui::text_view::more_mark().to_str().unwrap_or("MORE") }
fn columns(d: &Detail) -> usize { if plx::has_cc(d) && !d.is_show { 3 } else { 2 } }
fn column_x(i: usize, n: usize) -> f32 {
    plx_ui::consts::MARGIN_X + i as f32 * (plx_ui::consts::SCR_W - 2.0 * plx_ui::consts::MARGIN_X) / n as f32
}

fn information(d: &Detail) -> Vec<(&'static str, String)> {
    use plx_os::i18n::msg;
    let released = look::words::date(&d.aired);
    [
        (msg::browse_detail_released(), if released.is_empty() && d.year > 0 { d.year.to_string() } else { released }),
        (msg::browse_detail_runtime(), if d.dur_ms > 0 { look::words::runtime(d.dur_ms) } else { String::new() }),
        (msg::browse_detail_rated(), d.rating.clone()),
        (msg::browse_detail_origins(), d.countries.join(", ")),
    ].into_iter().filter(|r| !r.1.is_empty()).collect()
}

/// `English (AC3 5.1)`, as Plex names a track.
fn track_name(s: &plx_data::metadata::Stream) -> String {
    let layout = match (s.layout.split('(').next().unwrap_or_default(), s.channels) {
        ("" , 1) | ("mono", _) => "Mono".to_owned(),
        ("", 2) | ("stereo", _) => "Stereo".to_owned(),
        (l, _) => l.to_owned(),
    };
    let how = [s.codec.to_uppercase(), layout].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    [s.lang.clone(), if how.is_empty() { how } else { format!("({how})") }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

fn languages(d: &Detail) -> Vec<(&'static str, String)> {
    use plx_os::i18n::msg;
    if d.is_show { return Vec::new() }
    let picked = d.audio.iter().find(|a| a.selected).or(d.audio.first());
    [
        (msg::browse_detail_original_audio(), d.audio.first().map(|a| a.lang.clone()).unwrap_or_default()),
        (msg::browse_detail_audio(), picked.map(track_name).unwrap_or_default()),
    ].into_iter().filter(|r| !r.1.is_empty()).collect()
}

impl DetailScreen {
    /// The Information section's one stop: MORE, or (a show, which has no file) a stop that only brings the columns up.
    pub(super) fn plx_about_rect(&self, d: &Detail, top: f32, tracks: bool, measure: &dyn Measure) -> Rect {
        if tracks { more_rect(d, top, measure) } else { Rect::new(plx_ui::consts::MARGIN_X, top + COLUMNS_AIR, 520.0, 300.0) }
    }

    pub(super) fn plx_draw_about(&self, p: Painter, d: &Detail, top: f32, tracks: bool, focused: bool, measure: &dyn Measure) {
        use plx_os::i18n::msg;
        let n = columns(d);
        let w = (plx_ui::consts::SCR_W - 2.0 * plx_ui::consts::MARGIN_X) / n as f32 - 76.8;
        for (i, (title, rows)) in [(msg::browse_detail_information(), information(d)), (msg::browse_detail_languages(), languages(d))].into_iter().enumerate() {
            let x = column_x(i, n);
            let mut y = top + COLUMNS_AIR;
            line(p, title, x, y, 41.5, TITLE_SIZE, theme::TEXT_PRIMARY, true, measure);
            y += 41.5 + 32.4;
            for (key, value) in rows {
                line(p, key, x, y, 29.8, 25, KEY_INK, false, measure);
                let (run, _) = measure.fit_line_measured(&value, w, 29, true);
                line(p, &run.to_string_lossy(), x, y + 29.8, 35.0, 29, theme::TEXT_PRIMARY, true, measure);
                y += 29.8 + 35.0 + 28.1;
            }
        }
        if tracks {
            let r = more_rect(d, top, measure);
            if focused { p.rrect(r, 10.8, 10.8, look::FOCUS_FILL) }
            line(p, more_word(), r.x + 15.1, r.y, r.h, 25, if focused { look::FOCUS_INK } else { theme::TEXT_PRIMARY }, true, measure);
        }
        if n == 3 {
            let x = column_x(2, n);
            let y = top + COLUMNS_AIR;
            line(p, msg::browse_detail_accessibility(), x, y, 41.5, TITLE_SIZE, theme::TEXT_PRIMARY, true, measure);
            let y = y + 41.5 + 32.4;
            plx_appkit::plx_hero::draw_badge(p, x, y + 16.5, &plx_appkit::plx_hero::Badge { text: "CC".into(), ring: false }, measure);
            TextView::new(msg::browse_detail_closed_captions(), 26, theme::TEXT_PRIMARY).with_measure(measure).leading(36.3).max_lines(6)
                .h(HAlign::Left).draw(p, Rect::new(x, y + 33.0 + 15.1 + 9.0, w, 0.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sections_come_in_our_order_and_an_empty_one_is_left_out() {
        let mut d = Detail { is_show: true, ..Default::default() };
        assert_eq!(order(&d).collect::<Vec<_>>(), [section::SectionId::About]);
        d.seasons.push(plx_data::metadata::Season { rk: "1".into(), index: 1, title: String::new(), leaf_count: 10, viewed_leaf_count: 4 });
        d.related.push(Default::default());
        assert_eq!(order(&d).collect::<Vec<_>>(), [section::SectionId::Season, section::SectionId::Related, section::SectionId::About]);
        assert_eq!(season_progress(&d, 0), Some(0.4));
    }
}
