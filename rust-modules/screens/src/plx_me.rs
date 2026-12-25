//! PlxTizen fork: **Your profile** (plx-tizen `src/main.ts` `showMe`, `style.css` `.me-head`, `.wtile`, `.tile-badge`): who you are over
//! three rows: what you watched (wide cards with the episode and the day), what you rated and reviewed (its stars in the poster's corner,
//! a review's words under it), and your Watchlist. It draws [`plx_appkit::plx_social::Me`]; a title opens this server's copy, else its
//! catalogue page.
use std::borrow::Cow;

use plx_appkit::plx_social::{Me, Mine, Mirror, SocialReq};
use plx_appkit::watch_party::WatchPartyReq;
use plx_data::pms::PmsMovie;
use plx_machine::machine::{
    Canon, Cx, Delivery, Edge, Effects, Enter, EntryId, FocusKey, FocusTarget, Fx, GroupId, Handled, InputEvent, InputKind, Key, LogicalState, Machine, Measure,
};
use plx_machine::present::Provenance;
use plx_ui::cards::{CardEvent, CardSource, Kind, RowStyle, SectionSpec, Stack, StackEvent, StackPage, Tile, TileLabel};
use plx_ui::consts::*;
use plx_ui::plx_look::activity as words;
use plx_ui::screen::{At, DrawFrame, FocusSource, Focusable, FocusedCard, HitSource, Link, Dir, RenderStrategy, Screen, ScreenEvent};

use plx_ui::widgets::{Art, PageGround};
use plx_ui::{theme, Painter, Rect};

use super::registry::{tile_facts, AppFx, CardKeys, CardPageMemory, ContentArg, ContentLike, ContentReq, PageMemory, PersonLike};

const ROWS: usize = 3;
const HISTORY: usize = 0;
const RATED: usize = 1;
const GROUP: [GroupId; ROWS] = [GroupId(0), GroupId(1), GroupId(2)];
const HEAD_GROUP: GroupId = GroupId(8);
const FIRST_CARD: u32 = 0x1000;

// style.css, at 1080 lines (1vh = 10.8, 1vw = 19.2)
const FACE: Rect = Rect { x: MARGIN_X, y: 97.2, w: 176.0, h: 176.0 };
const HEAD_H: f32 = FACE.y + FACE.h + 64.8;
const TEXT_X: f32 = MARGIN_X + FACE.w + 44.2;
const NAME: i32 = 76;
const LINE: i32 = 26;
/// A row that is not the first stands here.
const ROW_TOP: f32 = 97.2;
const HEADING: f32 = 69.0;
const TITLE: i32 = 35;
const WIDE_LINES: f32 = 162.0;
/// Under a poster row: its label, as on Home.
const POSTER_LINES: f32 = plx_ui::plx_look::HOME_ROW_AIR + 32.0;

/// The watch history's cards (`.wtile`): 21vw x 11.8vw.
static WIDE: RowStyle = RowStyle { w: 403.2, h: 226.6, gap: 30.7, under_tile: 0.0, focus_scale: 1.08, ..RowStyle::PLX_POSTERS };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sec { Head, Row(usize) }

/// A row's cards.
struct Cards<'a> { row: usize, items: &'a [Mine], keys: &'a CardKeys, today: Option<[i32; 3]> }

fn key(row: usize, rk: &str) -> String { format!("{row}|{rk}") }

impl<H: ContentLike> CardSource<H> for Cards<'_> {
    fn len(&self) -> usize { self.items.len() }
    fn elem(&self, i: usize) -> u32 { self.items.get(i).and_then(|m| self.keys.elem_for(m.item.sid, &key(self.row, &m.item.rk))).unwrap_or(0) }
    fn index_of(&self, e: &u32) -> Option<usize> {
        let id = self.keys.get(*e)?;
        self.items.iter().position(|m| m.item.sid == id.sid && key(self.row, &m.item.rk) == id.rk)
    }
    fn art(&self, i: usize) -> Art<'_> {
        match self.items.get(i) {
            Some(m) if self.row == HISTORY => Art::Thumb { sid: m.item.sid.raw(), key: if m.wide.is_empty() { &m.item.thumb } else { &m.wide }, res: (640, 360) },
            m => Art::Poster(m.map(|m| tile_facts::of(&m.item))),
        }
    }
    fn label(&self, i: usize) -> TileLabel {
        let Some(m) = self.items.get(i).filter(|_| self.row != HISTORY) else { return TileLabel::default() }; // `overlay` writes under every wide card
        let label = super::registry::captions::plx_poster_label(&m.item);
        let words = if m.spoiler { words::spoilers().to_owned() } else if m.text.is_empty() { return label }
            else { format!("\u{201c}{}\u{201d}", m.text.split_whitespace().collect::<Vec<_>>().join(" ")) };
        TileLabel { title_face: label.title_face, ..TileLabel::from_lines([Some(m.item.title.clone()), Some(words)]) }
    }
    fn a11y_title(&self, i: usize) -> Option<Cow<'_, str>> { self.items.get(i).map(|m| Cow::Borrowed(m.item.title.as_str())) }
    fn subject(&self, i: usize) -> Option<Cow<'_, str>> { self.items.get(i).map(|m| Cow::Borrowed(m.item.rk.as_str())) }
    fn overlay(&self, p: Painter, i: usize, tile: &Tile, measure: &dyn Measure) {
        let Some(m) = self.items.get(i) else { return };
        let r = tile.rect;
        if self.row == HISTORY {
            let (x, mut y) = (r.cx() - WIDE.w * 0.5, r.cy() + WIDE.h * 0.5 + 21.6);
            let sub = m.episode.as_ref().map_or_else(|| if m.item.year > 0 { m.item.year.to_string() } else { String::new() },
                |(season, number, title)| format!("{} \u{b7} {title}", plx_ui::fmt::episode_address(*season, *number)));
            for (text, size, bold, alpha) in [(m.item.title.as_str(), 27, true, 1.0), (&sub, 23, false, 0.7), (&day(&m.date, self.today), 21, false, 0.5)] {
                if !text.is_empty() {
                    let (run, _) = measure.fit_line_measured(text, WIDE.w, size, bold);
                    p.text(run.as_ptr(), x, y, size, theme::with_a(theme::TINT_WHITE, alpha), 0, i32::from(bold));
                }
                y += size as f32 * 1.25 + 4.3;
            }
        } else if self.row == RATED && m.stars > 0.0 {
            let text = words::stars(m.stars, true);
            let (run, w) = measure.fit_line_measured(&text, r.w, 21, false);
            let badge = Rect::new(r.x + 9.7, r.y + r.h - 9.7 - 35.0, w + 23.8, 35.0);
            p.rrect(badge, 16.2, 16.2, [10.0 / 255.0, 8.0 / 255.0, 14.0 / 255.0, 0.78]);
            p.text(run.as_ptr(), badge.x + 11.9, plx_gfx::text::text_vcenter_y(21, 0, badge.cy()), 21, plx_ui::plx_look::title::AMBER, 0, 0);
        }
    }
}

/// `Today`, `Yesterday`, `24 Dec`.
fn day(iso: &str, today: Option<[i32; 3]>) -> String {
    let Some(on) = plx_appkit::plx_social::local_day(iso) else { return String::new() };
    if today == Some(on) { return words::today().to_owned() }
    let next = |[y, m, d]: [i32; 3]| {
        let long = match m { 2 => if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
        if d < long { [y, m, d + 1] } else if m < 12 { [y, m + 1, 1] } else { [y + 1, 1, 1] }
    };
    if today == Some(next(on)) { return words::yesterday().to_owned() }
    let date = plx_ui::plx_look::title::words::date(&format!("{}-{:02}-{:02}", on[0], on[1], on[2]));
    date.rsplit_once(' ').map_or(date.clone(), |(day, _)| day.to_owned())
}

struct Page {
    entry: EntryId,
    keys: CardKeys,
    /// The answers the keys were made from.
    revision: Option<u32>,
    today: Option<[i32; 3]>,
    /// The first card has taken the focus.
    seated: bool,
    /// The page came back to a card that has to land again.
    returning: bool,
    ground: PageGround,
    lit: bool,
}

impl Page {
    fn me<'a, H: ContentLike>(&self, cx: &Cx<'a, H>) -> Option<&'a Me> { H::screen_inputs(cx).watch_party.social.me().map(|me| &**me) }
    fn row(me: &Me, row: usize) -> &[Mine] { match row { HISTORY => &me.history, RATED => &me.rated, _ => &me.watchlist } }
    fn shown(me: &Me) -> impl Iterator<Item = usize> + '_ { (0..ROWS).filter(|r| !Self::row(me, *r).is_empty()) }

    fn sync<H: ContentLike + PersonLike>(&mut self, cx: &Cx<'_, H>) -> bool {
        let social = &H::screen_inputs(cx).watch_party.social;
        if self.revision == Some(social.revision) { return false }
        self.revision = Some(social.revision);
        self.today = H::today(cx);
        if let Some(me) = self.me(cx) {
            let all: Vec<_> = (0..ROWS).flat_map(|row| Self::row(me, row).iter().map(move |m| (m.item.sid, key(row, &m.item.rk)))).collect();
            self.keys.intern_all(all.iter().map(|(sid, rk)| (*sid, rk.as_str())), "profile");
        }
        true
    }

    fn mine<'a, H: ContentLike>(&self, cx: &Cx<'a, H>, elem: u32) -> Option<(usize, usize, &'a Mine)> {
        let id = self.keys.get(elem)?;
        let me = self.me(cx)?;
        (0..ROWS).find_map(|row| Self::row(me, row).iter().enumerate().find(|(_, m)| m.item.sid == id.sid && key(row, &m.item.rk) == id.rk).map(|(i, m)| (row, i, m)))
    }

    fn open<H: ContentLike>(&self, cx: &Cx<'_, H>, elem: u32, fx: &mut Effects<'_, H>) {
        let Some((_, _, m)) = self.mine(cx, elem) else { return };
        let to = match (m.item.rk.starts_with("plex://"), m.item.guid) {
            (true, Some(hex)) => ContentArg::Catalog { hex },
            (true, None) => return,
            _ => ContentArg::Detail { sid: m.item.sid, rk: m.item.rk.clone() },
        };
        fx.push(Fx::App(AppFx::Content(ContentReq::Push(to))));
    }

    fn draw_head(&self, p: Painter, sid: u16, me: &Me, measure: &dyn Measure) {
        plx_ui::plx_widgets::face(p, sid, &me.name, &me.thumb, FACE, 76, measure);
        let (name, _) = measure.fit_line_measured(&me.name, SCR_W - TEXT_X - MARGIN_X, NAME, true);
        p.text(name.as_ptr(), TEXT_X, plx_gfx::text::text_vcenter_y(NAME, 1, FACE.cy() - 27.0), NAME, theme::TINT_WHITE, 0, 1);
        let cy = FACE.cy() + 45.0;
        let mut x = TEXT_X;
        let run = |p: Painter, text: &str, x: &mut f32, bold: bool, ink: [f32; 4]| {
            let (line, w) = measure.fit_line_measured(text, SCR_W, LINE, bold);
            p.text(line.as_ptr(), *x, plx_gfx::text::text_vcenter_y(LINE, i32::from(bold), cy), LINE, ink, 0, i32::from(bold));
            *x += w;
        };
        if let Some(plan) = &me.plan {
            let text = words::pass(plan);
            let w = measure.fit_line_measured(&text, SCR_W, LINE, true).1 + 41.0;
            p.rrect(Rect::new(x, cy - 23.0, w, 46.0), 23.0, 23.0, plx_ui::plx_look::title::AMBER);
            let mut at = x + 20.5;
            run(p, &text, &mut at, true, [0.102, 0.078, 0.024, 1.0]);
            x += w + 22.7;
        }
        let since = plx_os::i18n::local_calendar_date(me.joined).map(|[y, m, _]| {
            let date = plx_ui::plx_look::title::words::date(&format!("{y}-{m:02}-01"));
            words::since(date.split_once(' ').map_or("", |d| d.1))
        });
        let parts = [since, (me.reviews > 0).then(|| words::reviews(me.reviews)), (me.friends > 0).then(|| words::friends(me.friends))];
        for (i, part) in parts.into_iter().flatten().enumerate() {
            if i > 0 {
                x += 14.0;
                run(p, "\u{b7}", &mut x, false, theme::with_a(theme::TINT_WHITE, 0.78));
                x += 14.0;
            }
            run(p, &part, &mut x, false, theme::with_a(theme::TINT_WHITE, 0.78));
        }
    }
}

impl<H: ContentLike + PersonLike> StackPage<H> for Page {
    type Key = Sec;
    type Cards<'a> = Cards<'a>;

    fn revision(&self, _cx: &Cx<'_, H>) -> u64 { u64::from(self.revision.unwrap_or(0)) }
    fn pending(&self, cx: &Cx<'_, H>, want: &u32) -> bool { self.returning && self.keys.get(*want).is_some() && self.mine(cx, *want).is_none() }
    fn sections(&self, cx: &Cx<'_, H>, out: &mut Vec<SectionSpec<Sec>>) {
        out.push(SectionSpec::new(Sec::Head, Kind::Custom { height: HEAD_H, focusable: false }, HEAD_GROUP).named("head"));
        let Some(me) = self.me(cx) else { return };
        for row in Self::shown(me) {
            let style = if row == HISTORY { &WIDE } else { &RowStyle::PLX_POSTERS };
            out.push(SectionSpec::new(Sec::Row(row), Kind::Shelf { style, heading: HEADING }, GROUP[row]).named_at("shelf", row));
        }
    }
    fn fallback(&self, _cx: &Cx<'_, H>, out: &mut Vec<Sec>) { out.extend((0..ROWS).map(Sec::Row)); }
    fn cards<'a>(&'a self, cx: &'a Cx<'_, H>, k: Sec) -> Option<Cards<'a>> {
        let Sec::Row(row) = k else { return None };
        self.me(cx).map(|me| Cards { row, items: Self::row(me, row), keys: &self.keys, today: self.today })
    }
    fn pinned(&self, k: Sec) -> bool { matches!(k, Sec::Row(_)) }
    /// The first row stands under who you are, the others at the top.
    fn reveal_margin(&self, k: Sec) -> f32 { if k == Sec::Row(HISTORY) { HEAD_H } else { ROW_TOP } }
    fn shelf_foot(&self, _cx: &Cx<'_, H>, k: Sec) -> f32 { if k == Sec::Row(HISTORY) { WIDE_LINES } else { POSTER_LINES } }
    fn caption_policy(&self, _cx: &Cx<'_, H>, _k: Sec) -> Option<plx_ui::caption_policy::CaptionPolicy> { Some(super::registry::captions::plx_poster_policy()) }
    fn card_has_menu(&self, cx: &Cx<'_, H>, _k: Sec, elem: &u32) -> bool { self.mine(cx, *elem).is_some_and(|m| own(&m.2.item) && super::registry::item_has_menu(&m.2.item)) }
    fn draw_heading(&self, k: Sec, f: &mut DrawFrame<'_, '_, H>, r: Rect, lift: f32) {
        let Sec::Row(row) = k else { return };
        let title = [words::history(), words::rated_row(), words::watchlist()][row];
        let (run, _) = f.measure.fit_line_measured(title, SCR_W, TITLE, true);
        f.painter.alpha(f.page_alpha).text(run.as_ptr(), MARGIN_X, r.y - lift, TITLE, theme::TINT_WHITE, 0, 1);
    }
    fn custom_draw(&self, k: Sec, f: &mut DrawFrame<'_, '_, H>, r: Rect, _scroll: f32) {
        let (Sec::Head, Some(me)) = (k, self.me(f.cx)) else { return };
        if r.y + r.h > 0.0 { self.draw_head(f.painter.alpha(f.page_alpha).translate(0.0, r.y), H::screen_inputs(f.cx).current_server.raw(), me, f.measure) }
    }
}

/// Is the title on a server of ours?
fn own(item: &PmsMovie) -> bool { !item.rk.starts_with("plex://") }

pub struct MeScreen {
    page: Page,
    stack: Stack<Sec>,
}

impl LogicalState for MeScreen {
    fn write(&self, w: &mut Canon) {
        w.u32(self.page.entry.0).bool(self.page.seated).bool(self.page.returning).u32(self.page.keys.next).u32(self.page.keys.keys.len() as u32);
        self.stack.write(w);
    }
    fn probe(&self, out: &mut String) { out.push_str(&format!("me cards={}", self.page.keys.keys.len())); }
}

impl MeScreen {
    pub fn new(entry: EntryId) -> Self {
        MeScreen { page: Page { entry, keys: CardKeys::new(FIRST_CARD), revision: None, today: None, seated: false, returning: false, ground: PageGround::new(), lit: false }, stack: Stack::new(entry) }
    }
    pub fn restore(&mut self, memory: &CardPageMemory) {
        self.page.keys.merge(&memory.cards, FIRST_CARD, "profile");
        (self.page.revision, self.page.returning, self.page.seated) = (None, true, true);
    }
    fn view<H: ContentLike + PersonLike>(&self) -> impl Focusable<H> + '_ { self.stack.view(&self.page) }
    fn ask<H: ContentLike>(&self, req: SocialReq, fx: &mut Effects<'_, H>) { fx.push(Fx::App(AppFx::WatchParty(WatchPartyReq::Social(req)))) }

    /// The first card takes the focus once there is one.
    fn seat<H: ContentLike + PersonLike>(&mut self, cx: &Cx<'_, H>, fx: &mut Effects<'_, H>) {
        let Some(row) = self.page.me(cx).filter(|_| !self.page.seated).and_then(|me| Page::shown(me).next()) else { return };
        self.page.seated = true;
        fx.push(Fx::Deliver(fx.from(), Delivery::Screen(ScreenEvent::Enter(Enter::Fresh { focus: FocusTarget::FirstInGroupAnimated(GROUP[row]) }))));
    }
}

plx_ui::focusable_via_view!(MeScreen, H: [ContentLike + PersonLike], view);

impl<H: ContentLike + PersonLike> Machine<H> for MeScreen {
    type Ev = ScreenEvent<H>;
    fn step(&mut self, ev: &Self::Ev, cx: &Cx<'_, H>, fx: &mut Effects<'_, H>) -> Handled {
        if self.page.sync(cx) { fx.invalidate(Provenance::Input) }
        let card = match self.stack.on(&self.page, ev, cx, fx) { Some(StackEvent::Card(_, card)) => Some(card), _ => None };
        match ev {
            ScreenEvent::RestoreMemory(PageMemory::Person(memory)) => { self.restore(memory); Handled::Yes }
            ScreenEvent::Mount => { self.ask(SocialReq::Me, fx); Handled::Yes }
            ScreenEvent::Tick(_) => {
                if !self.page.lit { self.page.lit = true; self.page.ground.jump_target(PageGround::page_target(None)) }
                self.seat(cx, fx);
                Handled::Yes
            }
            ScreenEvent::Enter(_) | ScreenEvent::Uncover => { fx.invalidate(Provenance::Nav); Handled::Yes }
            ScreenEvent::FocusMoved { to, .. } => {
                if let Some((row, i, _)) = self.page.mine(cx, to.elem) {
                    self.page.returning = false;
                    // the next page is read while there are cards ahead
                    if row == HISTORY && self.page.me(cx).is_some_and(|me| me.more && i + 6 >= me.history.len()) { self.ask(SocialReq::MoreHistory, fx) }
                }
                fx.invalidate(Provenance::Input);
                Handled::Yes
            }
            ScreenEvent::PressCommit(_) => {
                if let Some(CardEvent::Activate(elem)) = card { self.page.open(cx, elem, fx) }
                Handled::Yes
            }
            ScreenEvent::PressHold(_) => {
                if !matches!(card, Some(CardEvent::Hold(_))) { return Handled::No }
                fx.push(Fx::App(AppFx::Content(ContentReq::ItemMenu)));
                Handled::Yes
            }
            ScreenEvent::Input(InputEvent { kind: InputKind::Key { key: Key::Back, edge: Edge::Down, .. }, .. }) => {
                fx.push(Fx::App(AppFx::Content(ContentReq::Back)));
                Handled::Yes
            }
            _ => Handled::No,
        }
    }
}

impl<H: ContentLike + PersonLike> Screen<H> for MeScreen {
    fn focused_card<'a>(&self, cx: &Cx<'a, H>, focus: Option<FocusKey<u32>>, at: Option<At>) -> Option<FocusedCard<'a>> {
        let key = focus.filter(|k| k.entry == self.page.entry)?;
        let item = self.page.mine(cx, key.elem).map(|m| &m.2.item).filter(|item| own(item))?;
        Some(FocusedCard::new(item, at.and_then(|at| Focusable::<H>::place(self, &key.elem, cx, at))))
    }
    fn redraw_focused(&self, f: &mut DrawFrame<'_, '_, H>, focus: Option<FocusKey<u32>>) { self.stack.view(&self.page).redraw_focused(f, focus); }
    fn glides(&self) -> bool { true }
    fn held_step_ms(&self) -> Option<u32> { Some(super::registry::CARD_REPEAT_MS) }
    fn name(&self) -> &'static str { super::registry::word::PERSON }
    fn state(&self) -> &dyn LogicalState { self }
    fn crumb(&self, _cx: &Cx<'_, H>) -> Option<Cow<'_, str>> { None }
    fn prepare(&mut self, _b: &mut plx_ui::frame::Budget, _cx: &Cx<'_, H>) {}
    fn draw(&mut self, f: &mut DrawFrame<'_, '_, H>) {
        let p = f.painter.alpha(f.page_alpha);
        self.page.ground.draw(p, Rect::FULL);
        let social = &H::screen_inputs(f.cx).watch_party.social;
        if let Some(me) = social.me() {
            self.stack.view(&self.page).paint(f);
            if Page::shown(me).next().is_none() { say(p, words::nothing_yet(), 540.0, f.measure) }
        } else {
            say(p, if matches!(social.me, Mirror::Failed) { words::failed() } else { plx_ui::plx_look::find::words::loading() }, 540.0, f.measure);
        }
    }
    fn render(&self) -> RenderStrategy { RenderStrategy::Page }
    fn focus_source(&self) -> FocusSource { FocusSource::Engine }
    fn hit_source(&self) -> HitSource { HitSource::Engine }
    fn links(&self, out: &mut Vec<Link>) {
        let there: Vec<GroupId> = (0..ROWS).filter_map(|row| self.stack.group(Sec::Row(row))).collect();
        for pair in there.windows(2) {
            out.push(Link { from: pair[0], dir: Dir::Down, to: pair[1] });
            out.push(Link { from: pair[1], dir: Dir::Up, to: pair[0] });
        }
    }
    fn memory_at(&self, _focus: Option<FocusKey<u32>>) -> PageMemory { PageMemory::Person(CardPageMemory { cards: self.page.keys.clone(), ..Default::default() }) }
    fn as_any(&self) -> Option<&dyn std::any::Any> { Some(self) }
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> { Some(self) }
}

fn say(p: Painter, text: &str, cy: f32, measure: &dyn Measure) {
    let (run, w) = measure.fit_line_measured(text, SCR_W, 30, false);
    p.text(run.as_ptr(), (SCR_W - w) * 0.5, plx_gfx::text::text_vcenter_y(30, 0, cy), 30, theme::with_a(theme::TINT_WHITE, 0.7), 0, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_said_the_short_way() {
        let on = |today| day("2026-12-31T12:00:00Z", Some(today));
        assert_eq!((on([2026, 12, 31]), on([2027, 1, 1]), on([2027, 1, 2])), ("Today".into(), "Yesterday".into(), "31 Dec".into()));
        assert_eq!((day("2024-02-29T12:00:00Z", Some([2024, 3, 1])), day("", None)), ("Yesterday".into(), String::new()));
    }

    #[test]
    fn a_title_in_two_rows_is_two_cards() {
        let mut keys = CardKeys::new(FIRST_CARD);
        let sid = plx_plex::plex::ServerId::UNSET;
        assert_ne!(keys.intern(sid, &key(HISTORY, "42"), "t"), keys.intern(sid, &key(2, "42"), "t"));
    }
}
