//! PlxTizen fork: two list pages of a title (plx-tizen `src/main.ts` `showActivity`, and the Edition list): what you and your Plex friends
//! did with it, and a film's other editions. They read [`plx_appkit::plx_social::SocialView`], for the title it says is shown.
use std::borrow::Cow;

use plx_appkit::plx_social::{Edition, SocialView, TitleSocial};
use plx_machine::machine::{Canon, Cx, Edge, Effects, EntryId, FocusKey, Fx, GroupId, Handled, InputEvent, InputKind, Key, LogicalState, Machine, NavOp};
use plx_plex::plex::community::{Activity, Did};
use plx_ui::form::{Form, FormId, FormSection, FormTable, RowKey, RowKind};
use plx_ui::frame::Budget;
use plx_ui::plx_look::activity as words;
use plx_ui::route_screen::RouteLayout;
use plx_ui::screen::{DrawFrame, FocusSource, HitSource, RenderStrategy, Screen, ScreenEvent};
use plx_ui::table::Row;
use plx_ui::table_screen::{Header, TableScreen};
use plx_ui::Rect;

use super::family::{form_activate, form_focus, InnerHost, SettingsPage};
use super::registry::{word, AppFx, ContentArg, ContentReq};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum List { Activity, Editions }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct RowId(u16);
impl FormId for RowId {
    fn key(&self) -> RowKey { RowKey(1 + u32::from(self.0)) }
}

struct State { sel: RowKey }
impl LogicalState for State {
    fn write(&self, w: &mut Canon) { w.u32(self.sel.0); }
    fn probe(&self, out: &mut String) { out.push_str(&format!("plx-list sel={}", self.sel.0)); }
}

pub struct ListPage {
    entry: EntryId,
    list: List,
    title: String,
    copy: String,
    form: FormTable<RowId, u16, SettingsPage>,
    state: State,
    /// The answers it was built from: the title it is asked about may be said a frame after it opens.
    revision: Option<u32>,
}

/// `You`, or their Plex name.
pub(crate) fn who(name: &str, me: &str) -> String {
    if name.eq_ignore_ascii_case(me) { words::you().to_owned() } else { name.to_owned() }
}

/// `Reviewed · S1 · E3 · Pilot · ★★★★☆ · “Great”`
fn what(a: &Activity) -> String {
    let did = match a.did { Did::Watched => words::watched(), Did::Watchlisted => words::watchlisted(), Did::Rated => words::rated(), Did::Reviewed => words::reviewed(), Did::Commented => words::commented() };
    let mut parts = vec![did.to_owned()];
    if let Some((season, number, title)) = &a.episode {
        parts.push(plx_ui::fmt::episode_address(*season, *number));
        parts.push(title.clone());
    }
    if a.stars > 0.0 { parts.push(words::stars(a.stars, false)) }
    if a.spoiler { parts.push(words::spoilers().to_owned()) } else if !a.text.is_empty() { parts.push(format!("\u{201c}{}\u{201d}", a.text.split_whitespace().collect::<Vec<_>>().join(" "))) }
    parts.join(" \u{b7} ")
}

fn edition_line(e: &Edition) -> String {
    let length = if e.dur_ms > 0 { plx_ui::plx_look::title::words::runtime(e.dur_ms) } else { String::new() };
    [length, crate::detail::plx_resolution(&e.resolution)].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" \u{b7} ")
}

pub(crate) fn edition_name(e: &Edition) -> String { if e.name.is_empty() { words::standard().to_owned() } else { e.name.clone() } }

fn rows(list: List, title: &TitleSocial, me: &str) -> Form<RowId, u16, SettingsPage> {
    let mut section = FormSection::new("");
    match list {
        List::Activity => for (i, a) in title.activity.iter().enumerate() {
            let day = plx_appkit::plx_social::local_day(&a.date).map(|[y, m, d]| plx_ui::plx_look::title::words::date(&format!("{y}-{m:02}-{d:02}"))).unwrap_or_default();
            section = section.item(RowId(i as u16), RowKind::Button, i as u16, Row::new(who(&a.who, me)).detail(what(a)).value(day));
        }
        List::Editions => for (i, e) in title.editions.iter().enumerate() {
            section = section.item(RowId(i as u16), RowKind::Button, i as u16, Row::new(edition_name(e)).detail(edition_line(e)).checked(e.rk == title.rk));
        }
    }
    Form::new().section(section)
}

impl ListPage {
    pub fn new(entry: EntryId, list: List, social: &SocialView, me: &str) -> Self {
        let mut page = ListPage { entry, list, title: String::new(), copy: String::new(), form: FormTable::page(super::registry::BAND), state: State { sel: RowId(0).key() }, revision: None };
        page.load(social, me);
        page
    }

    /// The focus onto the row that is chosen.
    fn seat(&self) -> Fx<InnerHost> {
        use plx_machine::machine::{Delivery, InstanceId, MachineId};
        Fx::Deliver(MachineId::Instance(InstanceId(0)), Delivery::Screen(ScreenEvent::Enter(plx_ui::screen::Enter::Fresh {
            focus: plx_ui::screen::FocusTarget::Elem(FocusKey { entry: self.entry, elem: self.state.sel.0 }),
        })))
    }

    /// Whether it changed.
    fn load(&mut self, social: &SocialView, me: &str) -> bool {
        if self.revision == Some(social.revision) { return false }
        self.revision = Some(social.revision);
        self.title = social.shown_title.clone();
        let Some(title) = social.shown() else { return true };
        let first = match self.list { List::Activity => 0, List::Editions => title.editions.iter().position(|e| e.rk == title.rk).unwrap_or(0) as u16 };
        self.copy = match self.list { List::Activity => words::activity_copy(&self.title), List::Editions => words::editions_copy(title.editions.len()) };
        self.form.set(rows(self.list, title, me), Some(&RowId(first)));
        self.form.table.list_focused = true;
        self.state.sel = RowId(first).key();
        true
    }

    fn view(&self) -> TableScreen<'_> {
        let name = match self.list { List::Activity => words::activity(), List::Editions => words::edition() };
        TableScreen::new(Header::new(RouteLayout::screen(), Some(&self.title), name, &self.copy), &self.form.table, GroupId(0), self.entry).keyed(&self.form)
    }
}

impl Machine<InnerHost> for ListPage {
    type Ev = ScreenEvent<InnerHost>;
    fn step(&mut self, ev: &Self::Ev, cx: &Cx<'_, InnerHost>, fx: &mut Effects<'_, InnerHost>) -> Handled {
        match ev {
            ScreenEvent::Mount => {
                fx.push(self.seat());
                Handled::Yes
            }
            ScreenEvent::Tick(t) => {
                let inputs = &cx.views.inputs;
                if self.load(&inputs.watch_party.social, inputs.profile.user.as_ref().map_or("", |u| u.title.as_str())) {
                    fx.invalidate(plx_machine::present::Provenance::Input);
                    fx.push(self.seat());
                }
                self.form.table.update(t.dt(), RouteLayout::screen().sectioned_table().h);
                Handled::Yes
            }
            ScreenEvent::FocusMoved { to, .. } => {
                form_focus(&mut self.form, to.elem);
                if let Some(key) = self.form.key_at(self.form.table.sel.max(0) as usize) { self.state.sel = key; }
                Handled::Yes
            }
            ScreenEvent::Activate(key) => {
                let Some(i) = form_activate(&self.form, *key, fx) else { return Handled::Yes };
                let shown = cx.views.inputs.watch_party.social.shown();
                if let (List::Editions, Some(title)) = (self.list, shown) {
                    if let Some(other) = title.editions.get(usize::from(i)).filter(|e| e.rk != title.rk) {
                        fx.push(Fx::App(AppFx::Content(ContentReq::Push(ContentArg::Detail { sid: title.sid, rk: other.rk.clone() }))));
                    }
                }
                fx.push(Fx::Nav(NavOp::Pop));
                Handled::Yes
            }
            ScreenEvent::Input(InputEvent { kind: InputKind::Key { key: Key::Right, edge: Edge::Down, .. }, .. }) => Handled::Yes,
            _ => Handled::No,
        }
    }
}

plx_ui::focusable_via_view!(ListPage, InnerHost, view);

impl Screen<InnerHost> for ListPage {
    fn name(&self) -> &'static str { word::WATCH_PARTY }
    fn state(&self) -> &dyn LogicalState { &self.state }
    fn crumb(&self, _cx: &Cx<'_, InnerHost>) -> Option<Cow<'_, str>> { Some(Cow::Borrowed(&self.title)) }
    fn prepare(&mut self, _b: &mut Budget, _cx: &Cx<'_, InnerHost>) {}
    fn draw(&mut self, f: &mut DrawFrame<'_, '_, InnerHost>) {
        plx_ui::screen::Part::<InnerHost>::draw(&mut self.view(), f, Rect::FULL);
    }
    fn render(&self) -> RenderStrategy { RenderStrategy::Page }
    fn focus_source(&self) -> FocusSource { FocusSource::Engine }
    fn hit_source(&self) -> HitSource { HitSource::Engine }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_says_what_was_done() {
        let a = Activity { who: "ana".into(), avatar: String::new(), did: Did::Reviewed, episode: Some((1, 3, "Pilot".into())), stars: 4.0, text: "So\ngood".into(), spoiler: false, date: String::new() };
        let line = what(&a);
        assert!(line.starts_with("Reviewed") && line.contains("Pilot") && line.contains("★★★★☆") && line.ends_with("“So good”"), "{line}");
        assert!(what(&Activity { spoiler: true, ..a }).ends_with("Contains spoilers"));
        assert_eq!((who("Ana", "ana"), who("leo", "ana")), ("You".into(), "leo".into()));
        let cut = Edition { rk: "1".into(), name: String::new(), dur_ms: 0, resolution: "4k".into() };
        assert_eq!((edition_name(&cut), edition_line(&cut)), ("Standard".into(), "4K".into()));
    }
}
