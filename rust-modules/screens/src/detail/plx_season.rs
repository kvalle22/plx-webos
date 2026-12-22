//! PlxTizen fork: **a show's seasons** (plx-tizen `src/ui/season.ts`, style.css `.season-*`, `.ep`): the show's logo with the season's two
//! buttons, a pill per season, and the open season's episodes as a list. It is a mode of the show's own page: the item, the season
//! loading and the element keys stay the page's (`super`), so a tab here is the page's `Located::Season` and a row its
//! `Located::Episode`; this file answers the page's focus and drawing questions while [`Mode`] is open.
use super::hero::HeroCtl;
use super::*;
use plx_data::metadata::Episode;
use plx_machine::machine::Measure;
use plx_ui::icons::Icon;
use plx_ui::text_view::TextView;
use plx_ui::widgets::Art;
use look::words;
use plx_sections::line;

const HEAD_Y: f32 = 54.0;
const HEAD_H: f32 = 97.2;
const LOGO_W: f32 = 499.2;
const TABS_Y: f32 = 183.6;
const TAB_H: f32 = 55.3;
const TAB_PAD: f32 = 25.9;
const TAB_GAP: f32 = 13.0;
const TAB_SIZE: i32 = 28;
const LIST_Y: f32 = 280.8;
const LIST_FOOT: f32 = 216.0;
const PAD: f32 = 17.3;
const STILL_W: f32 = 384.0;
const STILL_H: f32 = 216.0;
const ROW_H: f32 = STILL_H + 2.0 * PAD;
const PITCH: f32 = ROW_H + 15.1;
const TEXT_X: f32 = PAD + STILL_W + 49.9;
const X: f32 = plx_ui::consts::MARGIN_X;
const W: f32 = plx_ui::consts::SCR_W - 2.0 * plx_ui::consts::MARGIN_X;

/// The seasons are open, and where the viewer is in them. Not logical state: the page's hash knows the focus and the season.
#[derive(Default)]
pub(super) struct Mode {
    pub open: bool,
    /// Opened as a page of its own (a season on Home, an episode's Go to Season): Back leaves, it doesn't show the title page.
    pub own_page: bool,
    /// The focus goes to the season's episode as soon as its list is in hand...
    pub to_list: bool,
    /// ...and it is this season's, not the one it was asked from.
    target: Option<usize>,
    /// The episode each season was left on, by season.
    left: std::collections::HashMap<String, String>,
    pub scroll: f32,
    tab_scroll: f32,
}

/// The list's scroll for row `i` of `n`: the row at the top of the list, until the list's end is on screen.
pub(super) fn scroll_for(i: usize, n: usize) -> f32 {
    let end = n as f32 * PITCH + LIST_FOOT - (plx_ui::consts::SCR_H - LIST_Y);
    (i as f32 * PITCH).min(end.max(0.0))
}

/// The rows on screen at `scroll`.
fn visible(scroll: f32, n: usize) -> std::ops::Range<usize> {
    let first = ((scroll - ROW_H) / PITCH).floor().max(0.0) as usize;
    let last = ((scroll + plx_ui::consts::SCR_H - LIST_Y) / PITCH).ceil().max(0.0) as usize;
    first.min(n)..(last + 1).min(n)
}

fn row_rect(i: usize, scroll: f32) -> Rect { Rect::new(X, LIST_Y + i as f32 * PITCH - scroll, W, ROW_H) }

/// The episode a season opens on: the one in progress, else the first unwatched, else the first.
fn first_to_watch(d: &Detail) -> usize {
    d.episodes.iter_loaded().find(|(_, e)| e.resume_ms > 0 || !e.watched).map_or(0, |(i, _)| i)
}

fn all_watched(d: &Detail) -> bool {
    d.seasons.get(d.cur_season).is_some_and(|s| s.watched())
}

impl DetailScreen {
    /// Open the seasons on season `i`.
    pub(super) fn open_season<H: ContentLike>(&mut self, i: usize, d: &Detail, fx: &mut Effects<'_, H>) {
        self.season_mode.open = true;
        self.season_mode.own_page = false;
        self.season_mode.scroll = 0.0;
        self.switch_season(i, d, fx);
    }

    /// Show season `i`, with the focus on its episode once they are there.
    pub(super) fn switch_season<H: ContentLike>(&mut self, i: usize, d: &Detail, fx: &mut Effects<'_, H>) {
        self.season_mode.to_list = true;
        self.season_mode.target = Some(i);
        self.pending_season = None;
        if i != d.cur_season && i < d.seasons.len() {
            fx.push(Fx::App(AppFx::Store(StoreId::Metadata, StoreCmd::Metadata(MetadataCmd::LoadSeason(i)))));
        }
    }

    /// The row the open season's focus belongs on, `None` while it has none.
    fn season_seat(&self, d: &Detail) -> Option<usize> {
        let left = d.seasons.get(d.cur_season).and_then(|s| self.season_mode.left.get(&s.rk)).and_then(|rk| d.episodes.position(rk));
        d.episodes.nearest_loaded(left.unwrap_or_else(|| first_to_watch(d)))
    }

    fn season_acts(d: &Detail) -> [HeroCtl; 2] {
        [HeroCtl::Shuffle, if all_watched(d) { HeroCtl::MarkUnwatched } else { HeroCtl::MarkWatched }]
    }

    fn act_label(ctl: HeroCtl) -> &'static str {
        match ctl {
            HeroCtl::Shuffle => words::shuffle(),
            HeroCtl::MarkUnwatched => words::mark_unwatched(),
            _ => words::mark_watched(),
        }
    }

    fn act_rects(&self, d: &Detail, focus: Option<HeroCtl>, measure: &dyn Measure) -> Vec<Rect> {
        let acts = Self::season_acts(d);
        let x = X + self.season_logo(d).painted(logo_band(0.0), measure).w + 32.4;
        plx_appkit::plx_hero::buttons(acts.iter().map(|c| Self::act_label(*c)), focus.and_then(|c| acts.iter().position(|a| *a == c)),
            x, HEAD_Y + (HEAD_H - plx_appkit::plx_hero::BTN_H) * 0.5, measure)
    }

    fn season_logo<'a>(&self, d: &'a Detail) -> HeroLogo<'a> {
        let rung = LogoRung::Custom { area: 1.0e9, band_h: HEAD_H, w_max: LOGO_W, h_max: HEAD_H, fallback_sz: 49, descent_share: 1.0 };
        HeroLogo::new(d.sid.raw(), d.logo.as_deref().unwrap_or(&d.rk), &d.title, rung)
    }

    fn tab_rects(&self, d: &Detail, measure: &dyn Measure) -> Vec<Rect> {
        let mut x = X - self.season_mode.tab_scroll;
        d.seasons.iter().enumerate().map(|(i, s)| {
            let w = 2.0 * TAB_PAD + measure.fit_line_measured(&plx_ui::fmt::season_identity(s.index, &s.title), f32::INFINITY, TAB_SIZE, i == d.cur_season).1;
            let r = Rect::new(x, TABS_Y, w, TAB_H);
            x += w + TAB_GAP;
            r
        }).collect()
    }

    pub(super) fn season_groups(&self, d: &Detail, loading: bool, out: &mut Vec<GroupSpec>) {
        let mut group = |id, kind, seat, edge, extent, len, elem| out.push(GroupSpec { id, kind, seat, reachable: AxisMask::BOTH, edge, extent, len, elem });
        let (g, s) = (EdgeRule::Geometric, EdgeRule::Stop);
        group(hero::HERO_GROUP, GroupKind::Row { wrap: false }, Seat::First, [s, g, s, s], Rect::new(X, HEAD_Y, W, HEAD_H), 2, ElemKind::Control);
        group(season::SEASON_GROUP, GroupKind::Row { wrap: false }, Seat::Nearest, [g, g, s, s], Rect::new(X, TABS_Y, W, TAB_H), d.seasons.len(), ElemKind::Control);
        if !loading && !d.episodes.is_empty() {
            group(episodes::EPISODES_GROUP, GroupKind::Column, Seat::Nearest, [g, s, s, s],
                Rect::new(X, LIST_Y, W, plx_ui::consts::SCR_H - LIST_Y), d.episodes.len(), ElemKind::Card);
        }
    }

    pub(super) fn season_step(&self, d: &Detail, at: Located, dir: Dir) -> Option<u32> {
        match at {
            Located::Hero(ctl) => {
                let acts = Self::season_acts(d);
                let i = acts.iter().position(|a| *a == ctl)?;
                row_move(i, acts.len(), dir).map(|j| acts[j].elem())
            }
            Located::Season(i) => row_move(i, d.seasons.len(), dir).and_then(season::elem),
            Located::Episode(i, _) => {
                let j = match dir { Dir::Up => i.checked_sub(1)?, Dir::Down => i + 1, _ => return None };
                d.episodes.get(j)?;
                episodes::elem(j, episodes::Row::Still)
            }
            _ => None,
        }
    }

    pub(super) fn season_valid(&self, d: &Detail, at: Located, loading: bool) -> bool {
        match at {
            Located::Hero(ctl) => Self::season_acts(d).contains(&ctl),
            Located::Season(i) => i < d.seasons.len(),
            Located::Episode(i, episodes::Row::Still) => !loading && d.episodes.get(i).is_some(),
            _ => false,
        }
    }

    pub(super) fn season_place(&self, d: &Detail, at: Located, focus: Option<HeroCtl>, how: At, measure: &dyn Measure) -> Option<(Rect, usize)> {
        match at {
            Located::Hero(ctl) => {
                let i = Self::season_acts(d).iter().position(|a| *a == ctl)?;
                Some((*self.act_rects(d, focus, measure).get(i)?, i))
            }
            Located::Season(i) => Some((*self.tab_rects(d, measure).get(i)?, i)),
            Located::Episode(i, _) => Some((row_rect(i, if how == At::Drawn { self.season_scroll.pos } else { self.season_mode.scroll }), i)),
            _ => None,
        }
    }

    /// Where the focus stands when what it held is not on this page (the season was switched, the seasons were just opened).
    pub(super) fn season_reconcile(&self, d: &Detail, want: Option<Located>, loading: bool) -> Option<u32> {
        // a season the page was opened on by its number is still to be asked for (`pump_restore`)
        let asked = self.restore_intent.as_ref().and_then(|r| r.spot.season).map(|n| d.seasons.iter().position(|s| s.index == n));
        let here = self.season_mode.target.is_none_or(|i| i == d.cur_season) && asked.flatten().is_none_or(|i| i == d.cur_season);
        if self.season_mode.to_list && here && !loading {
            if let Some(i) = self.season_seat(d) { return self.key_of(Located::Episode(i, episodes::Row::Still)) }
        }
        if want.is_some_and(|at| self.season_valid(d, at, loading)) { return None }
        // a press on the watched button turns it into its other face
        if let Some(Located::Hero(ctl)) = want {
            if ctl.is_watch() { return Some(Self::season_acts(d)[1].elem()) }
        }
        // an episode that is gone (a season's list lands before its rows have their keys): this season's
        let row = if loading { None } else { self.season_seat(d) };
        row.and_then(|i| self.key_of(Located::Episode(i, episodes::Row::Still))).or_else(|| self.key_of(Located::Season(d.cur_season)))
    }

    pub(super) fn season_group_seat(&self, d: &Detail, group: GroupId) -> Option<u32> {
        if group == hero::HERO_GROUP { return Some(HeroCtl::Shuffle.elem()) }
        if group == episodes::EPISODES_GROUP { return self.key_of(Located::Episode(self.season_seat(d)?, episodes::Row::Still)) }
        self.key_of(Located::Season(d.cur_season))
    }

    /// The focus moved on this page: the season remembers its episode, the list and the pills follow.
    pub(super) fn season_focused(&mut self, d: &Detail, at: Located, measure: &dyn Measure) {
        match at {
            Located::Episode(i, _) => {
                self.season_mode.to_list = false;
                self.season_mode.scroll = scroll_for(i, d.episodes.len());
                if let (Some(s), Some(e)) = (d.seasons.get(d.cur_season), d.episodes.get(i)) {
                    self.season_mode.left.insert(s.rk.clone(), e.rk.clone());
                }
            }
            Located::Season(i) => {
                if let Some(r) = self.tab_rects(d, measure).get(i) {
                    self.season_mode.tab_scroll = (r.x + self.season_mode.tab_scroll + r.w - (X + W)).max(0.0);
                }
            }
            _ => {}
        }
    }

    pub(super) fn season_tick<H: ContentLike>(&mut self, d: &Detail, focused: Option<Located>, loading: bool, now: u32, dt: f32, fx: &mut Effects<'_, H>) {
        self.season_now = now;
        self.season_scroll.step(self.season_mode.scroll, K_SCROLL, dt);
        if self.season_scroll.vel.abs() > 0.01 { fx.note(PresentEvent::Motion) }
        if loading { return }
        let row = match focused { Some(Located::Episode(i, _)) => Some(i), _ => None };
        let on = visible(self.season_mode.scroll, d.episodes.len());
        self.ask_episodes(d, on.start, on.end, row, now, fx);
    }

    /// A press on one of the season's own controls; an episode's is the page's.
    pub(super) fn season_press<H: ContentLike>(&mut self, d: &Detail, ctl: HeroCtl, fx: &mut Effects<'_, H>, meta: plx_data::metadata::MetadataView<'_>) {
        let Some(s) = d.seasons.get(d.cur_season) else { return };
        match ctl {
            // ponytail: one episode at random; ours then goes on in a random order, which needs a shuffled queue in Płyń's player
            HeroCtl::Shuffle if !d.episodes.is_empty() => {
                if let Some(i) = d.episodes.nearest_loaded(self.season_now as usize % d.episodes.len()) {
                    self.play_episode_at(i, true, None, fx, meta);
                }
            }
            HeroCtl::MarkWatched | HeroCtl::MarkUnwatched => fx.push(Fx::App(AppFx::Store(
                StoreId::ViewState,
                StoreCmd::ViewState(ViewStateCmd::Request {
                    sid: d.sid,
                    rk: s.rk.clone(),
                    scope: plx_data::viewstate::Scope::Season { show_rk: d.rk.clone(), index: s.index },
                    write: if ctl == HeroCtl::MarkWatched { plx_data::viewstate::Write::Watched } else { plx_data::viewstate::Write::Unwatched },
                    guid: String::new(),
                }),
            ))),
            _ => {}
        }
    }

    pub(super) fn draw_season_page<H: ContentLike + crate::registry::MetadataLike>(&self, f: &mut DrawFrame<'_, '_, H>, d: &Detail, loading: bool) {
        let p = f.painter;
        let measure = f.measure;
        let (sid, art) = self.plx_art(Some(d));
        draw_ground(p, sid.raw(), art);
        let focus = f.focus.current.filter(|k| k.entry == self.entry).and_then(|k| self.locate(k.elem, H::metadata(f.cx)));

        let logo = self.season_logo(d);
        let h = logo.painted(logo_band(0.0), measure).h;
        logo.draw(p, logo_band((HEAD_H - h).max(0.0) * 0.5), measure);
        let act = match focus { Some(Located::Hero(c)) => Some(c), _ => None };
        for (ctl, r) in Self::season_acts(d).into_iter().zip(self.act_rects(d, act, measure)) {
            let icon = if ctl == HeroCtl::Shuffle { None } else { Some(Icon::Check) };
            plx_appkit::plx_hero::draw_button_with(p, r, Self::act_label(ctl), act == Some(ctl), ctl == HeroCtl::MarkUnwatched, measure,
                |p, at, ink| match icon {
                    Some(icon) => plx_ui::icons::draw(p, icon, at, ink),
                    None => plx_ui::icons::draw_svg(p, plx_ui::icons::Svg::new(SHUFFLE), at, ink),
                });
        }

        for (i, (r, s)) in self.tab_rects(d, measure).into_iter().zip(&d.seasons).enumerate() {
            if r.x > plx_ui::consts::SCR_W || r.x + r.w < 0.0 { continue }
            let (current, on) = (i == d.cur_season, focus == Some(Located::Season(i)));
            let (ground, ink) = if on { (look::FOCUS_FILL, look::FOCUS_INK) }
                else { ([1.0, 1.0, 1.0, if current { 0.2 } else { 0.08 }], [1.0, 1.0, 1.0, if current { 1.0 } else { 0.85 }]) };
            p.rrect(r, TAB_H * 0.5, TAB_H * 0.5, ground);
            line(p, &plx_ui::fmt::season_identity(s.index, &s.title), r.x + TAB_PAD, r.y, r.h, TAB_SIZE, ink, current, measure);
        }

        if loading || d.episodes.is_empty() {
            let text = if loading { words::loading() } else { words::no_episodes() };
            line(p, text, X, LIST_Y + 43.2, 39.0, 32, [1.0, 1.0, 1.0, 0.75], false, measure);
            return;
        }
        let _clip = f.clip(p, Rect::new(0.0, LIST_Y - 5.0, plx_ui::consts::SCR_W, plx_ui::consts::SCR_H - LIST_Y + 5.0));
        let hide = hide_spoilers(f.cx);
        for i in visible(self.season_scroll.pos, d.episodes.len()) {
            let r = row_rect(i, self.season_scroll.pos);
            match d.episodes.get(i) {
                Some(e) => draw_episode(p, d, e, r, matches!(focus, Some(Located::Episode(j, _)) if j == i), hide, measure),
                None => p.rrect(Rect::new(r.x + PAD, r.y + PAD, STILL_W, STILL_H), 10.8, 10.8, [1.0, 1.0, 1.0, 0.1]),
            }
        }
    }

    pub(super) fn season_stops(&self, d: &Detail) -> Vec<(u32, Activate)> {
        let mut v: Vec<_> = Self::season_acts(d).iter().map(|c| (c.elem(), Activate::Press)).collect();
        v.extend((0..d.seasons.len()).filter_map(|i| season::elem(i)).map(|e| (e, Activate::Press)));
        v.extend(visible(self.season_scroll.pos, d.episodes.len()).filter_map(|i| episodes::elem(i, episodes::Row::Still)).map(|e| (e, Activate::Press)));
        v
    }

    pub(super) fn season_label(ctl: HeroCtl) -> String { Self::act_label(ctl).to_owned() }
}

/// **The one place "Hide spoilers" (Settings, worker D) reaches the title page's module.** The lead connects it: read
/// `H::screen_inputs(cx)`'s `session.plx().hide_spoilers` here; off is the default.
fn hide_spoilers<H: ContentLike>(_cx: &Cx<'_, H>) -> bool { false }

fn logo_band(lift: f32) -> Rect { Rect::new(X, HEAD_Y - lift, LOGO_W, HEAD_H) }

/// The show's art, softened, under our shade from the left.
fn draw_ground(p: Painter, sid: u16, path: &str) {
    if !path.is_empty() {
        // ponytail: a small copy stretched, the same stand-in for a blur as the title page's
        let (tex, w, h) = plx_ui::widgets::resolve_tex_wh_on(sid, path, 160, 90, 0);
        if tex != 0 && w > 0.0 { p.tex(tex, Rect::FULL.cover(w, h), 0.0, [1.0; 4]) }
    }
    let ink = |a: f32| [0.078, 0.063, 0.125, a];
    let half = plx_ui::consts::SCR_W * 0.5;
    p.grad4(Rect::new(0.0, 0.0, half, plx_ui::consts::SCR_H), [ink(0.82), ink(0.6), ink(0.6), ink(0.82)]);
    p.grad4(Rect::new(half, 0.0, half, plx_ui::consts::SCR_H), [ink(0.6), ink(0.3), ink(0.3), ink(0.6)]);
}

/// One row. `hide`: the viewer wants no spoilers, so an episode not started yet shows its still blurred and its summary unread.
fn draw_episode(p: Painter, d: &Detail, e: &Episode, r: Rect, focused: bool, hide: bool, measure: &dyn Measure) {
    let hide = hide && !e.watched && e.resume_ms <= 0;
    if focused { p.rrect(r, 17.3, 17.3, [1.0, 1.0, 1.0, 0.12]) }
    let still = Rect::new(r.x + PAD, r.y + PAD, STILL_W, STILL_H);
    if focused { p.rring(Rect::new(still.x - 4.9, still.y - 4.9, still.w + 9.8, still.h + 9.8), 15.7, 4.9, [1.0; 4]) }
    let started = e.resume_ms > 0 && e.dur_ms > 0;
    let row = plx_data::pms::PmsMovie {
        sid: d.sid, rk: e.rk.clone(), kind: plx_data::pms::KIND_EPISODE, thumb: e.thumb.clone(), still: e.thumb.clone(), art: d.art.clone(),
        watched: e.watched && !started, resume_ms: e.resume_ms, dur_ns: e.dur_ms * 1_000_000, ..Default::default()
    };
    if hide {
        p.rrect(still, 10.8, 10.8, [1.0, 1.0, 1.0, 0.1]);
        let (tex, w, _) = plx_ui::widgets::resolve_tex_wh_on(d.sid.raw(), &e.thumb, 32, 18, 0);
        if tex != 0 && w > 0.0 { p.tex(tex, still, 10.8, [1.0; 4]) }
    } else {
        plx_ui::widgets::card(p, still, Art::Still(Some(crate::registry::tile_facts::of(&row))), 10.8, false, 1.0, 0.0);
    }
    // the mark at a poster's size, in the still's corner
    if row.watched { plx_ui::widgets::watched_mark(p, Rect::new(still.x + still.w - 250.0, still.y, 250.0, still.h), 10.8) }
    if started {
        let bar = Rect::new(still.x, still.y + still.h - 7.6, still.w, 7.6);
        p.rect(bar, 0.0, [0.0, 0.0, 0.0, 0.55], [0.0, 0.0, 0.0, 0.55], 0.0);
        let done = Rect::new(bar.x, bar.y, bar.w * (e.resume_ms as f32 / e.dur_ms as f32).clamp(0.0, 1.0), bar.h);
        p.rect(done, 0.0, theme::RESUME_FILL, theme::RESUME_FILL, 0.0);
    }

    let (x, w) = (r.x + TEXT_X, r.w - TEXT_X - PAD);
    let summary = TextView::new(&e.summary, 25, [1.0, 1.0, 1.0, 0.88]).with_measure(measure).leading(34.7).max_lines(2);
    let summary_h = if e.summary.is_empty() { 0.0 } else { summary.line_count(w) as f32 * 34.7 };
    let y = r.cy() - (39.0 + 6.5 + 30.0 + 10.8 + summary_h) * 0.5;
    let title = if e.index > 0 { format!("{} \u{b7} {}", plx_ui::fmt::episode_address(0, e.index), e.title) } else { e.title.clone() };
    let (title, _) = measure.fit_line_measured(&title, w, 32, true);
    line(p, &title.to_string_lossy(), x, y, 39.0, 32, theme::TEXT_PRIMARY, true, measure);
    let meta = [if e.dur_ms > 0 { words::runtime(e.dur_ms) } else { String::new() }, words::date(&e.aired)]
        .into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" \u{b7} ");
    let end = x + line(p, &meta, x, y + 45.5, 30.0, 25, [1.0, 1.0, 1.0, 0.75], false, measure);
    plx_appkit::plx_hero::draw_scores(p, &e.ratings, end + 28.1, y + 45.5 + 15.0, 25, 0.9, measure);
    if hide {
        for i in 0..summary.line_count(w).min(2) { p.rrect(Rect::new(x, y + 45.5 + 30.0 + 10.8 + 9.0 + i as f32 * 34.7, w * 0.9, 16.0), 8.0, 8.0, [1.0, 1.0, 1.0, 0.14]) }
    } else if !e.summary.is_empty() {
        summary.draw(p, Rect::new(x, y + 45.5 + 30.0 + 10.8 + (34.7 - measure.cap_h(25)) * 0.5, w, 0.0));
    }
}

/// Our shuffle mark (plx-tizen `src/ui/util.ts` `ICON_SHUFFLE`).
const SHUFFLE: &str = "<svg viewBox='0 0 24 24'><path d='M16 3h5v5M4 20 21 3M21 16v5h-5M15 15l6 6M4 4l5 5' fill='none' stroke='#ffffff' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'/></svg>";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_puts_its_row_on_top_until_its_end_is_on_screen() {
        assert_eq!(scroll_for(0, 10), 0.0);
        assert_eq!(scroll_for(2, 10), 2.0 * PITCH);
        assert_eq!(scroll_for(9, 10), scroll_for(8, 10));
        assert_eq!(scroll_for(1, 2), 0.0, "a short season never scrolls");
    }
}
