//! **PlxTizen's options bar** (plx-tizen docs/LG-PLAN.md §3.7, `src/ui/home.ts` `barHtml`, style.css `.ctx-*`):
//! what holding OK on a card opens instead of the panel beside it. A bar along the bottom: what it is about
//! on the left, the options as round buttons on the right, Left / Right between them.
//!
//! Only the rows and the picture are ours. The focus cursor, the picks and what each one does stay the
//! menu's (`super`), which asks this file while [`super::ItemMenuScreen::bar`] is on.
use super::{hero_face, watchlist, Action, HeroCtl, ItemForm, ItemRow};
use plx_data::pms::{PmsMovie, KIND_EPISODE, KIND_MOVIE, KIND_SHOW};
use plx_machine::machine::Measure;
use plx_os::i18n::msg;
use plx_ui::consts::{SCR_H, SCR_W};
use plx_ui::form::{Form, FormSection, RowKind};
use plx_ui::icons::Icon;
use plx_ui::label::HAlign;
use plx_ui::table::Row;
use plx_ui::text_view::TextView;
use plx_ui::widgets::{Art, PosterMark};
use plx_ui::{theme, Painter, Rect};

const VH: f32 = SCR_H / 100.0;
const MARGIN_X: f32 = SCR_W * 0.025;
const PAD_X: f32 = 4.4 * VH;
const PAD_Y: f32 = 3.7 * VH;
const ART_W: f32 = 15.4 * VH;
const ART_H: f32 = 23.0 * VH;
const BTN_W: f32 = 15.0 * VH;
const BTN_GAP: f32 = 1.1 * VH;
const CIRCLE: f32 = 9.6 * VH;
const LABEL_GAP: f32 = 1.5 * VH;
const LABEL_SIZE: i32 = 22;
const LABEL_LEAD: f32 = 27.0;
const RADIUS: f32 = 3.1 * VH;
const PANEL_H: f32 = ART_H + 2.0 * PAD_Y;
const PANEL_Y: f32 = SCR_H - 4.4 * VH - PANEL_H;
const FOCUS_SCALE: f32 = 1.08;
/// The button column: the circle over a two-line name.
const BTN_H: f32 = CIRCLE + LABEL_GAP + 2.0 * LABEL_LEAD;

/// Our options for `m`, in our order (home.ts `itemActions`), plus Play from Start on a started title.
pub(super) fn form(m: &PmsMovie, from_deck: bool, face: Option<&watchlist::Face>) -> ItemForm {
    let mut sec = FormSection::new("");
    // A Watchlist title on no server has a catalog guid for a key: the Watchlist is all there is to do.
    if !m.rk.starts_with("plex://") {
        let leaf = matches!(m.kind, KIND_MOVIE | KIND_EPISODE);
        let mark = plx_ui::widgets::row_watch_state(&crate::registry::tile_facts::of(m));
        let counted = m.kind == KIND_SHOW && m.new_episodes > 0;
        let row = |label: &str, icon: Icon| Row::new(label.to_owned()).licon(icon);
        sec = sec
            .item_if(m.kind == KIND_EPISODE, ItemRow::GoToItem, RowKind::Button, Action::GoToItem(m.rk.clone()),
                row(msg::browse_menu_go_episode(), Icon::Play))
            .item_if(m.kind == KIND_EPISODE && !m.show_rk.is_empty(), ItemRow::GoToShow, RowKind::Button,
                Action::GoToShow(m.show_rk.clone(), if plx_ui::plx_look::title::SEASONS { 0 } else { m.season_index.max(0) }), row(msg::browse_menu_go_show(), Icon::Show))
            .item_if(!counted && mark != PosterMark::Watched, ItemRow::MarkWatched, RowKind::Button,
                Action::MarkWatched(m.rk.clone()), row(plx_ui::widgets::mark_watched_verb(), Icon::Check))
            .item_if(!counted && mark != PosterMark::None, ItemRow::MarkUnwatched, RowKind::Button,
                Action::MarkUnwatched(m.rk.clone()), row(plx_ui::widgets::mark_unwatched_verb(), Icon::Minus).destructive(true))
            .item_if(leaf && mark == PosterMark::InProgress, ItemRow::PlayFromStart, RowKind::Button,
                Action::PlayFromStart(m.rk.clone()), row(plx_ui::widgets::play_from_start_verb(), Icon::Restart))
            .item_if(from_deck, ItemRow::RemoveFromDeck, RowKind::Button, Action::RemoveFromDeck(m.rk.clone()),
                row(msg::browse_menu_remove_deck(), Icon::Close).destructive(true));
    }
    Form::new().section(watchlist::push_face(sec, face))
}

/// The title page's ⋯: `rows` as buttons, each handed back to the page (detail.ts `moreItems`).
pub(super) fn hero_form(rows: &[HeroCtl], can_play: bool) -> ItemForm {
    let mut sec = FormSection::new("");
    for &ctl in rows {
        let Some((icon, label)) = hero_face(ctl) else { continue };
        let label = if ctl == HeroCtl::Restart { plx_ui::plx_look::title::words::play_from_start().into() } else { label.to_string_lossy() };
        sec = sec.item(ItemRow::Hero(ctl), RowKind::Button, Action::Hero(ctl), Row::new(label).licon(icon))
            .disabled(!can_play && ctl.starts_playback());
    }
    Form::new().section(sec)
}

/// An episode of the season page (season.ts `options`): play it, from the start, its own page, watched.
pub(super) fn episode_form(m: &PmsMovie) -> ItemForm {
    let mark = plx_ui::widgets::row_watch_state(&crate::registry::tile_facts::of(m));
    let started = mark == PosterMark::InProgress;
    let play = if started { plx_ui::plx_look::title::words::resume_from(&plx_ui::fmt::clock(m.resume_ms)) }
        else { msg::browse_detail_play().to_owned() };
    let row = |label: &str, icon: Icon| Row::new(label.to_owned()).licon(icon);
    Form::new().section(FormSection::new("")
        .item(ItemRow::Play, RowKind::Button, Action::Play(m.rk.clone()), row(&play, Icon::Play))
        .item_if(started, ItemRow::PlayFromStart, RowKind::Button, Action::PlayFromStart(m.rk.clone()),
            row(plx_ui::widgets::play_from_start_verb(), Icon::Restart))
        .item(ItemRow::GoToItem, RowKind::Button, Action::GoToItem(m.rk.clone()), row(msg::browse_menu_go_episode(), Icon::Episode))
        .item_if(mark != PosterMark::Watched, ItemRow::MarkWatched, RowKind::Button, Action::MarkWatched(m.rk.clone()),
            row(plx_ui::widgets::mark_watched_verb(), Icon::Check))
        .item_if(mark != PosterMark::None, ItemRow::MarkUnwatched, RowKind::Button, Action::MarkUnwatched(m.rk.clone()),
            row(plx_ui::widgets::mark_unwatched_verb(), Icon::Minus).destructive(true)))
}

/// The loaded title as the bar's left side reads it.
pub(super) fn item_of(d: &plx_data::metadata::Detail) -> PmsMovie {
    let episode = d.kind == "episode";
    PmsMovie {
        sid: d.sid, rk: d.rk.clone(), title: d.title.clone(), show_title: d.show_title.clone(), show_rk: d.show_rk.clone(),
        kind: if episode { KIND_EPISODE } else if d.is_show { KIND_SHOW } else { KIND_MOVIE },
        year: d.year as _, thumb: d.thumb.clone(), still: if episode { d.thumb.clone() } else { String::new() }, art: d.art.clone(),
        season_index: d.season as _, ep_index: d.index as _, resume_ms: d.resume_ms, dur_ns: d.dur_ms * 1_000_000,
        ..Default::default()
    }
}

/// Episode `rk` of the season the page shows, as a row.
pub(super) fn episode_of(d: &plx_data::metadata::Detail, rk: &str) -> Option<PmsMovie> {
    let e = d.episodes.position(rk).and_then(|i| d.episodes.get(i))?;
    Some(PmsMovie {
        sid: d.sid, rk: e.rk.clone(), title: e.title.clone(), show_title: d.title.clone(), show_rk: d.rk.clone(), kind: KIND_EPISODE,
        thumb: e.thumb.clone(), still: e.thumb.clone(), art: d.art.clone(), season_index: e.season as _, ep_index: e.index as _,
        part: e.part.clone(), vcodec: e.vcodec.clone(), acodec: e.acodec.clone(), versions: e.versions.clone(),
        resume_ms: e.resume_ms, dur_ns: e.dur_ms * 1_000_000, watched: e.watched, unwatched: !e.watched, ..Default::default()
    })
}

fn icon(id: &ItemRow) -> Icon {
    match id {
        ItemRow::Hero(ctl) => hero_face(*ctl).map_or(Icon::Play, |f| f.0),
        ItemRow::GoToItem if plx_ui::plx_look::title::SEASONS => Icon::Episode,
        ItemRow::GoToShow => Icon::Show,
        ItemRow::MarkWatched => Icon::Check,
        ItemRow::MarkUnwatched => Icon::Minus,
        ItemRow::PlayFromStart => Icon::Restart,
        ItemRow::RemoveFromDeck => Icon::Close,
        ItemRow::WatchlistAdd => Icon::Bookmark,
        ItemRow::WatchlistRemove => Icon::BookmarkFill,
        _ => Icon::Play,
    }
}

/// Button `i` of `n`, from the bar's right edge: its circle and name as one stop.
pub(super) fn button(i: usize, n: usize) -> Rect {
    let right = SCR_W - MARGIN_X - PAD_X;
    let x = right - (n - i) as f32 * BTN_W - (n - i).saturating_sub(1) as f32 * BTN_GAP;
    Rect::new(x, PANEL_Y + (PANEL_H - BTN_H) * 0.5, BTN_W, BTN_H)
}

/// The row of buttons, for the focus group.
pub(super) fn extent(n: usize) -> Rect {
    let first = button(0, n.max(1));
    Rect::new(first.x, first.y, SCR_W - MARGIN_X - PAD_X - first.x, BTN_H)
}

/// The bar over its fade, `appear` in. `rows` are the buttons in order: identity, name, focused. `wide` shows an episode's
/// still at its own shape, not cut to a poster.
pub(super) fn draw(p: Painter, appear: f32, m: &PmsMovie, wide: bool, rows: &[(&ItemRow, &str, bool)], measure: &dyn Measure) {
    let p = p.alpha(appear);
    let ink = |a: f32| [0.039, 0.031, 0.078, a];
    let mid = SCR_H * 0.55;
    p.grad4(Rect::new(0.0, 0.0, SCR_W, mid), [ink(0.35), ink(0.35), ink(0.75), ink(0.75)]);
    p.grad4(Rect::new(0.0, mid, SCR_W, SCR_H - mid), [ink(0.75), ink(0.75), ink(0.9), ink(0.9)]);
    let p = p.translate(0.0, 40.0 * (1.0 - appear));

    let panel = Rect::new(MARGIN_X, PANEL_Y, SCR_W - 2.0 * MARGIN_X, PANEL_H);
    p.shadow(panel, RADIUS, 60.0, -10.0, [0.0, 0.0, 0.0, 0.45]);
    p.rrect(panel, RADIUS, RADIUS, [0.150, 0.136, 0.200, 0.95]);

    // what it is about
    let facts = plx_ui::tile::TileFacts { watched: false, resume: None, ..crate::registry::tile_facts::of(m) };
    let (art, picture) = if wide {
        (Rect::new(panel.x + PAD_X, panel.cy() - 9.0 * VH, 32.0 * VH, 18.0 * VH), Art::Still(Some(facts)))
    } else {
        (Rect::new(panel.x + PAD_X, panel.y + PAD_Y, ART_W, ART_H), Art::Poster(Some(facts)))
    };
    plx_ui::widgets::card(p, art, picture, 1.3 * VH, false, 1.0, 0.0);
    let x = art.x + art.w + PAD_X;
    let w = (extent(rows.len()).x - PAD_X - x).max(24.0 * VH);
    let episode = m.kind == KIND_EPISODE;
    let title = if m.show_title.is_empty() { &m.title } else { &m.show_title };
    let sub = if episode {
        [plx_ui::fmt::episode_address(i64::from(m.season_index), i64::from(m.ep_index)), m.title.clone()]
    } else {
        let kind = match m.kind {
            KIND_MOVIE => msg::browse_kind_movie().to_owned(),
            KIND_SHOW => msg::browse_kind_tv_show().to_owned(),
            _ => m.title.clone(), // a season, under its show's name
        };
        [kind, if m.year > 0 { m.year.to_string() } else { String::new() }]
    }.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" \u{b7} ");
    let title = TextView::new(title, 41, theme::TEXT_PRIMARY).bold().leading(45.0).max_lines(2).with_measure(measure);
    let sub = TextView::new(&sub, 25, [1.0, 1.0, 1.0, 0.7]).leading(31.0).max_lines(2).with_measure(measure);
    let frac = m.resume_frac();
    let (title_h, sub_h) = (title.measure_h(w), sub.measure_h(w));
    let bar_h = if frac.is_some() { 2.0 * VH + 6.0 } else { 0.0 };
    let y = panel.cy() - (title_h + 1.1 * VH + sub_h + bar_h) * 0.5;
    title.draw(p, Rect::new(x, y, w, title_h));
    let y = y + title_h + 1.1 * VH;
    sub.draw(p, Rect::new(x, y, w, sub_h));
    if let Some(frac) = frac {
        let track = Rect::new(x, y + sub_h + 2.0 * VH, w.min(30.0 * VH), 6.0);
        p.rrect(track, 3.0, 3.0, [1.0, 1.0, 1.0, 0.2]);
        p.rrect(Rect::new(track.x, track.y, (track.w * frac).max(6.0), track.h), 3.0, 3.0, theme::RESUME_FILL);
    }

    for (i, (id, name, focused)) in rows.iter().enumerate() {
        let b = button(i, rows.len());
        let circle = Rect::new(b.cx() - CIRCLE * 0.5, b.y, CIRCLE, CIRCLE);
        let r = CIRCLE * 0.5;
        let glyph = |s: f32| Rect::new(circle.cx() - s * 0.5, circle.cy() - s * 0.5, s, s);
        if *focused {
            let c = circle.scaled(FOCUS_SCALE);
            p.shadow(c, r * FOCUS_SCALE, 30.0, 12.0, [0.0, 0.0, 0.0, 0.45]);
            p.rrect(c, r * FOCUS_SCALE, r * FOCUS_SCALE, [0.925, 0.922, 0.941, 1.0]);
            plx_ui::icons::draw(p, icon(id), glyph(3.7 * VH * FOCUS_SCALE), [0.133, 0.133, 0.133, 1.0]);
        } else {
            p.rrect(circle, r, r, [1.0, 1.0, 1.0, 0.13]);
            plx_ui::icons::draw(p, icon(id), glyph(3.7 * VH), [1.0, 1.0, 1.0, 0.85]);
        }
        let name = TextView::new(name, LABEL_SIZE, [1.0, 1.0, 1.0, if *focused { 1.0 } else { 0.85 }])
            .h(HAlign::Center).leading(LABEL_LEAD).max_lines(3).with_measure(measure);
        let name = if *focused { name.bold() } else { name };
        name.draw(p, Rect::new(b.x, circle.y + CIRCLE + LABEL_GAP, BTN_W, 3.0 * LABEL_LEAD));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(m: &PmsMovie, deck: bool) -> Vec<ItemRow> {
        let mut f = plx_ui::form::FormTable::with_class(crate::registry::BAND, plx_ui::menu::Class::Action);
        f.set(form(m, deck, None), None);
        (0..f.table.n_rows() as usize).filter_map(|i| f.id_at(i).copied()).collect()
    }

    #[test]
    fn the_buttons_are_the_samsung_apps_in_its_order() {
        let started = PmsMovie { rk: "1".into(), show_rk: "2".into(), kind: KIND_EPISODE, resume_ms: 600_000,
            dur_ns: 1_800_000_000_000, ..Default::default() };
        assert_eq!(ids(&started, true), [ItemRow::GoToItem, ItemRow::GoToShow, ItemRow::MarkWatched,
            ItemRow::MarkUnwatched, ItemRow::PlayFromStart, ItemRow::RemoveFromDeck]);
        let fresh = PmsMovie { rk: "1".into(), kind: KIND_MOVIE, unwatched: true, ..Default::default() };
        assert_eq!(ids(&fresh, false), [ItemRow::MarkWatched]);
        let elsewhere = PmsMovie { rk: "plex://movie/x".into(), ..Default::default() };
        assert!(ids(&elsewhere, false).is_empty());
    }

    #[test]
    fn the_buttons_end_at_the_bars_padding_and_never_overlap() {
        for n in 1..=7 {
            assert!((button(n - 1, n).x + BTN_W - (SCR_W - MARGIN_X - PAD_X)).abs() < 0.01);
            for i in 1..n { assert!(button(i, n).x >= button(i - 1, n).x + BTN_W); }
        }
    }
}
