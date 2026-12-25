//! PlxTizen fork: **our hero on the Detail page** (plx-tizen `src/ui/detail.ts`), over `plx_appkit::plx_hero`. This file says what
//! the hero shows for an item, which controls it has and where they stand; focus, presses and what each one does stay
//! the page's (`super`), which asks here while `plx_look::title::HERO` is on.
use super::hero::{HeroCtl, HeroSet, Stops, MAX_CTLS};
use super::*;
use plx_appkit::plx_hero::{self, Badge, Hero, Rows};
use plx_data::metadata::Episode;
use plx_machine::machine::{Host, Measure};
use plx_ui::icons::Icon;
use plx_ui::plx_look::title as look;
use look::words;

/// The buttons, in our order (detail.ts `buttons`): Play, what is chosen before playing, watched, and ⋯ for the rest.
pub(super) fn row(set: HeroSet) -> ([HeroCtl; MAX_CTLS], usize) {
    let mut v = [HeroCtl::Play; MAX_CTLS];
    let mut n = 1;
    let watched = if set.mark == PosterMark::Watched { HeroCtl::MarkUnwatched } else { HeroCtl::MarkWatched };
    for (ctl, on) in [(HeroCtl::Audio, set.audio), (HeroCtl::Subtitles, set.subtitles), (HeroCtl::Together, set.together), (watched, true), (HeroCtl::More, set.more)] {
        if on {
            v[n] = ctl;
            n += 1;
        }
    }
    (v, n)
}

/// Whether the hero has `ctl` beside its buttons: the summary, an episode's links, the activity under them.
pub(super) fn above(set: HeroSet, ctl: HeroCtl) -> bool {
    match ctl {
        HeroCtl::Summary => set.summary,
        HeroCtl::GoToShow => set.go_show,
        HeroCtl::GoToSeason => set.go_season,
        HeroCtl::Activity => set.activity,
        _ => false,
    }
}

/// One step inside the hero: Left / Right along a row, Up / Down between the buttons, the links and the summary.
/// `button` is the one the row was left on. `None` leaves the hero.
pub(super) fn step(set: HeroSet, at: HeroCtl, dir: Dir, stops: Stops, button: HeroCtl) -> Option<HeroCtl> {
    if stops.full_trailer { return None }
    let link = set.go_show.then_some(HeroCtl::GoToShow);
    let summary = set.summary.then_some(HeroCtl::Summary);
    let (buttons, n) = row(set);
    let back = || buttons[..n].iter().copied().find(|c| *c == button || c.is_watch() && button.is_watch())
        .filter(|c| hero::focusable(*c, stops)).unwrap_or_else(|| hero::first_stop(set, stops));
    match (at, dir) {
        (HeroCtl::Summary, Dir::Down) => Some(link.unwrap_or_else(back)),
        (HeroCtl::Summary, _) => None,
        (HeroCtl::GoToShow | HeroCtl::GoToSeason, Dir::Up) => summary,
        (HeroCtl::GoToShow | HeroCtl::GoToSeason, Dir::Down) => Some(back()),
        (HeroCtl::GoToShow, Dir::Right) => set.go_season.then_some(HeroCtl::GoToSeason),
        (HeroCtl::GoToSeason, Dir::Left) => link,
        (HeroCtl::GoToShow | HeroCtl::GoToSeason, _) => None,
        (HeroCtl::Activity, Dir::Up) => Some(back()),
        (HeroCtl::Activity, _) => None,
        (_, Dir::Up) => link.or(summary),
        (_, Dir::Down) => set.activity.then_some(HeroCtl::Activity),
        (_, Dir::Left | Dir::Right) => {
            let i = buttons[..n].iter().position(|c| *c == at)?;
            plx_ui::focus::next_enabled_index(i, n, dir == Dir::Right, |j| hero::focusable(buttons[j], stops)).map(|j| buttons[j])
        }
    }
}

/// What ⋯ offers (detail.ts `moreItems`), plus Płyń's Select version and Also available, which ours has no place for.
pub(super) fn more(set: HeroSet, on_list: bool) -> Vec<HeroCtl> {
    [
        (HeroCtl::Restart, set.restart),
        (HeroCtl::Version, set.version),
        (HeroCtl::Alt, set.alt),
        (HeroCtl::Edition, set.edition),
        (if on_list { HeroCtl::Unlist } else { HeroCtl::Watchlist }, set.watchlist),
    ].into_iter().filter_map(|(ctl, on)| on.then_some(ctl)).collect()
}

/// The episode a show's Play starts (main.ts `nextEpisode`): the server's next one, else the first of what is listed.
pub(super) fn next_episode(d: &Detail) -> Option<&Episode> {
    d.on_deck.as_ref().or_else(|| d.play_episode())
}

/// `S2 · E5`, a special says so.
pub(super) fn code(season: i64, index: i64) -> String {
    if season == 0 { words::specials_episode(index) } else { plx_ui::fmt::episode_address(season, index) }
}

/// `1080p`, `4K`.
pub(crate) fn resolution(res: &str) -> String {
    if !res.is_empty() && res.bytes().all(|b| b.is_ascii_digit()) { format!("{res}p") } else { res.to_uppercase() }
}

/// Closed captions or SDH: not just any subtitle.
pub(super) fn has_cc(d: &Detail) -> bool {
    d.subs.iter().any(|s| s.sdh || s.title.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w.eq_ignore_ascii_case("cc") || w.eq_ignore_ascii_case("sdh")))
}

/// What the hero says about `d`.
pub(super) fn hero(d: &Detail, playable: bool, editions: usize) -> Hero<'_> {
    let episode = d.kind == "episode";
    let mut line: Vec<String> = if episode {
        vec![code(d.season, d.index), d.title.clone()]
    } else {
        d.genres.iter().take(4).cloned().collect()
    };
    if !d.rating.is_empty() { line.push(d.rating.clone()) }
    let mut badges = Vec::new();
    let mut badge = |text: String, ring| if !text.is_empty() { badges.push(Badge { text, ring }) };
    badge(d.edition.clone(), true);
    if editions > 1 { badge(plx_ui::plx_look::activity::editions(editions), true) }
    if !d.is_show {
        badge(resolution(&d.video_resolution), false);
        if has_cc(d) { badge("CC".into(), true) }
    }
    let released = words::date(&d.aired);
    let released = if released.is_empty() && d.year > 0 { d.year.to_string() } else { released };
    let length = if d.is_show {
        if d.seasons.is_empty() { String::new() } else { plx_os::i18n::msg::browse_detail_seasons(d.seasons.len() as i64) }
    } else if d.dur_ms > 0 { words::runtime(d.dur_ms) } else { String::new() };
    let how = if d.is_show || d.part.is_empty() { String::new() } else { how_it_plays(d, playable) };
    let names = |v: &mut dyn Iterator<Item = &str>| v.collect::<Vec<_>>().join(", ");
    let mut credits = Vec::new();
    if !d.directors.is_empty() { credits.push(words::directed_by(&names(&mut d.directors.iter().map(String::as_str)))) }
    if !d.cast.is_empty() { credits.push(words::starring(&names(&mut d.cast.iter().take(3).map(|c| c.tag.as_str())))) }
    Hero {
        sid: d.sid.raw(),
        logo: d.logo.as_deref().unwrap_or(if episode && !d.show_rk.is_empty() { &d.show_rk } else { &d.rk }),
        title: if episode && !d.show_title.is_empty() { &d.show_title } else { &d.title },
        line,
        badges,
        ratings: &d.ratings,
        summary: &d.summary,
        facts: vec![released, length, how],
        credits,
        links: episode && !d.show_rk.is_empty(),
        foot: look::HERO_FOOT - look::ACTIVITY_H,
    }
}

/// `Direct Play`, or what the server has to do to the file: ours always plays directly, Płyń may not.
fn how_it_plays(d: &Detail, playable: bool) -> String {
    use plx_media::route::Preview;
    if !playable { return words::direct_play().into() }
    match plx_media::route::detail_playback_preview(d, &[]) {
        Some((Preview::Converts, _)) => plx_os::i18n::msg::browse_detail_converts().into(),
        Some((Preview::OriginalAudioConverted, _)) => plx_os::i18n::msg::browse_detail_original_audio_converted().into(),
        _ => words::direct_play().into(),
    }
}

/// What plex.tv says of the title, as the page shows it (`plx_appkit::plx_social`).
#[derive(Default)]
pub(super) struct Extra {
    asked: bool,
    revision: u32,
    /// "Activity by You, Ana and 2 more", and the first three's name and picture.
    line: String,
    faces: Vec<(String, String)>,
    editions: usize,
}

impl DetailScreen {
    /// Ask once there is an item, and take in what has landed.
    pub(super) fn plx_extra<H: Host<Fx = AppFx>>(&mut self, inputs: &crate::registry::ScreenInputs, meta: plx_data::metadata::MetadataView<'_>, fx: &mut Effects<'_, H>) {
        use plx_appkit::{plx_social::SocialReq, watch_party::WatchPartyReq};
        let social = &inputs.watch_party.social;
        let Some(d) = self.detail(meta) else { return };
        let ask = (!self.extra.asked).then(|| SocialReq::Title { sid: d.sid, rk: d.rk.clone(), guid: d.guid.clone(), movie: d.kind == "movie" });
        let title = social.title(d.sid, &d.rk);
        if let Some(ask) = ask {
            self.extra.asked = true;
            fx.push(Fx::App(AppFx::WatchParty(WatchPartyReq::Social(ask))));
        } else if self.extra.revision == social.revision { return }
        self.extra.revision = social.revision;
        let me = inputs.profile.user.as_ref().map_or("", |u| u.title.as_str());
        let mut people: Vec<(String, String)> = Vec::new();
        for a in title.iter().flat_map(|t| &t.activity) {
            let name = crate::plx_lists::who(&a.who, me);
            if !people.iter().any(|p| p.0 == name) { people.push((name, a.avatar.clone())) }
        }
        let line = plx_ui::plx_look::activity::by(&people.iter().map(|p| p.0.as_str()).collect::<Vec<_>>());
        let editions = title.map_or(0, |t| t.editions.len());
        people.truncate(3);
        if (&line, editions) != (&self.extra.line, self.extra.editions) {
            (self.extra.line, self.extra.faces, self.extra.editions) = (line, people, editions);
            fx.invalidate(plx_machine::present::Provenance::Input);
        }
    }

    /// The audio and the subtitles Play would start with, as their buttons say them: `None` for no button (a show, or
    /// one audio track).
    fn plx_tracks(&self, d: &Detail, meta: plx_data::metadata::MetadataView<'_>) -> (Option<String>, Option<String>) {
        use plx_appkit::preplay_tracks::{audio_label, chosen, subtitle_label, TrackSet};
        if d.is_show || !meta.has_preplay_tracks(d.sid, d.play_rk(), taken_version(d)) { return (None, None) }
        let set = TrackSet { part_id: plx_plex::plex::part_id_of(d.streams_part()), audio: &d.audio, subs: &d.subs };
        let picks = meta.picks_of(d.sid, d.play_rk());
        let now = chosen(set, picks.iter().find(|p| p.is_for(set.part_id)));
        ((d.audio.len() > 1).then(|| audio_label(set, now.audio)), Some(subtitle_label(set, now.sub)))
    }

    pub(super) fn plx_set(&self, d: &Detail, mut set: HeroSet) -> HeroSet {
        let own = !d.is_show && set.tracks;
        set.audio = own && d.audio.len() > 1;
        set.subtitles = own;
        set.summary = !d.summary.is_empty();
        set.go_season = set.go_show && d.season > 0;
        set.restart &= !d.is_show;
        set.together = !d.is_show && !d.part.is_empty() && plx_ui::plx_look::social::TOGETHER;
        set.watchlist &= plx_ui::plx_look::watchlist();
        set.edition = self.extra.editions > 1;
        set.activity = !self.extra.line.is_empty();
        // our button marks the whole show, not the episode it goes on with
        if d.is_show { set.mark = if d.watched { PosterMark::Watched } else { PosterMark::None } }
        set.more = !more(set, false).is_empty();
        set
    }

    /// The buttons with their mark, words and whether they are lit.
    fn plx_buttons(&self, d: &Detail, set: HeroSet, meta: plx_data::metadata::MetadataView<'_>) -> Vec<(HeroCtl, Icon, String, bool)> {
        let (audio, subtitles) = self.plx_tracks(d, meta);
        let (ctls, n) = row(set);
        ctls[..n].iter().map(|&ctl| {
            let (icon, label, on) = match ctl {
                HeroCtl::Audio => (Icon::Audio, words::audio(audio.as_deref().unwrap_or_default()), false),
                HeroCtl::Subtitles => (Icon::Cc, words::subtitles(subtitles.as_deref().unwrap_or_default()), false),
                HeroCtl::MarkWatched => (Icon::Check, words::mark_watched().into(), false),
                HeroCtl::MarkUnwatched => (Icon::Check, words::mark_unwatched().into(), true),
                HeroCtl::More => (Icon::More, words::more().into(), false),
                HeroCtl::Together => (Icon::Group, plx_ui::plx_look::social::words::title().into(), false),
                _ => (Icon::Play, play_label(d), false),
            };
            (ctl, icon, label, on)
        }).collect()
    }

    pub(super) fn plx_focus<H: Host<Elem = u32>>(&self, cx: &Cx<'_, H>) -> Option<HeroCtl> {
        cx.focus.current.filter(|k| k.entry == self.entry).and_then(|k| HeroCtl::of_elem(k.elem))
    }

    /// Where `ctl` stands, in page coordinates.
    pub(super) fn plx_rect<H: Host<Elem = u32>>(&self, ctl: HeroCtl, cx: &Cx<'_, H>, meta: plx_data::metadata::MetadataView<'_>) -> Option<Rect> {
        let Some(d) = self.detail(meta) else {
            // nothing has landed: Play keeps the focus where it will stand
            return Some(Rect::new(plx_ui::consts::MARGIN_X, look::HERO_FOOT - look::ACTIVITY_H - plx_hero::BTN_H, plx_hero::BTN_H, plx_hero::BTN_H));
        };
        let set = self.hero_set(meta);
        let hero = hero(d, true, self.extra.editions);
        let rows = hero.rows(cx.measure);
        match ctl {
            HeroCtl::Summary => Some(rows.summary),
            HeroCtl::Activity => Some(plx_hero::activity_rect(&self.extra.line, self.extra.faces.len(), rows.buttons, cx.measure)),
            HeroCtl::GoToShow | HeroCtl::GoToSeason => {
                let i = usize::from(ctl == HeroCtl::GoToSeason);
                plx_hero::links(link_labels(set).into_iter(), rows.links, cx.measure).get(i).copied()
            }
            _ => {
                let buttons = self.plx_buttons(d, set, meta);
                let focus = self.plx_focus(cx);
                let at = |c: HeroCtl| buttons.iter().position(|b| b.0 == c);
                plx_hero::buttons(buttons.iter().map(|b| b.2.as_str()), focus.and_then(at), plx_ui::consts::MARGIN_X, rows.buttons, cx.measure)
                    .get(at(ctl)?).copied()
            }
        }
    }

    pub(super) fn plx_label(&self, ctl: HeroCtl, meta: plx_data::metadata::MetadataView<'_>) -> Option<String> {
        let d = self.detail(meta)?;
        let set = self.hero_set(meta);
        match ctl {
            HeroCtl::Summary => Some(d.summary.clone()),
            HeroCtl::Activity => Some(self.extra.line.clone()),
            HeroCtl::GoToShow => Some(words::go_to_show().into()),
            HeroCtl::GoToSeason => Some(words::go_to_season().into()),
            _ => self.plx_buttons(d, set, meta).into_iter().find(|b| b.0 == ctl).map(|b| b.2),
        }
    }

    /// The hero, in page coordinates. `only` draws that button alone (the lift of the control a panel grew out of),
    /// `without` leaves it out.
    pub(super) fn plx_draw_hero<H: ContentLike + crate::registry::MetadataLike>(
        &self, p: Painter, cx: &Cx<'_, H>, d: &Detail, only: Option<u32>, without: Option<u32>,
    ) {
        let meta = H::metadata(cx);
        let set = self.hero_set(meta);
        let playable = H::screen_inputs(cx).can_play();
        let hero = hero(d, playable, self.extra.editions);
        let rows: Rows = hero.rows(cx.measure);
        let focus = self.plx_focus(cx);
        if only.is_none() {
            hero.draw(p, f32::from(focus == Some(HeroCtl::Summary)), cx.measure);
            if set.activity {
                plx_hero::draw_activity(p, d.sid.raw(), &self.extra.line, &self.extra.faces, rows.buttons, focus == Some(HeroCtl::Activity), cx.measure);
            }
            let labels = link_labels(set);
            for (i, r) in plx_hero::links(labels.clone().into_iter(), rows.links, cx.measure).into_iter().enumerate() {
                let (ctl, icon) = [(HeroCtl::GoToShow, Icon::Show), (HeroCtl::GoToSeason, Icon::Sort)][i];
                plx_hero::draw_link(p, r, icon, labels[i], focus == Some(ctl), cx.measure);
            }
        }
        let buttons = self.plx_buttons(d, set, meta);
        let focused = focus.and_then(|c| buttons.iter().position(|b| b.0 == c));
        let rects = plx_hero::buttons(buttons.iter().map(|b| b.2.as_str()), focused, plx_ui::consts::MARGIN_X, rows.buttons, cx.measure);
        for (i, ((ctl, icon, label, on), r)) in buttons.iter().zip(rects).enumerate() {
            let elem = Some(ctl.elem());
            if only.is_some() && only != elem || without == elem { continue }
            let dim = if hero::focusable(*ctl, Stops { full_trailer: false, no_playback: !playable }) { 1.0 } else { 0.35 };
            plx_hero::draw_button(p.alpha(dim), r.scaled(self.ctl_pop.scale(i, cx.press).min(1.0)), *icon, label, focused == Some(i), *on, cx.measure);
        }
    }

    /// The small logo in the middle of the top once the page has left the hero (`.dt-top`).
    pub(super) fn plx_draw_top(&self, p: Painter, d: &Detail, scrolled: f32, measure: &dyn Measure) {
        if scrolled <= 0.0 { return }
        let hero = hero(d, true, 0);
        let rung = LogoRung::Custom { area: 1.0e9, band_h: 64.8, w_max: 384.0, h_max: 64.8, fallback_sz: 32, descent_share: 1.0 };
        HeroLogo::new(hero.sid, hero.logo, hero.title, rung).align(HAlign::Center)
            .draw(p.alpha(scrolled), Rect::new(plx_ui::consts::MARGIN_X, 37.8, plx_ui::consts::SCR_W - 2.0 * plx_ui::consts::MARGIN_X, 64.8), measure);
    }

    /// The art behind this page: the title's own, a show's for its episodes.
    pub(super) fn plx_art<'a>(&'a self, d: Option<&'a Detail>) -> (ServerId, &'a str) {
        match d {
            Some(d) => (d.sid, if d.art.is_empty() { &d.thumb } else { &d.art }),
            None => self.selected().map_or((self.sid, ""), |m| (m.sid, m.art.as_str())),
        }
    }

    /// How far the page has left the hero, 0..1.
    pub(super) fn plx_scrolled(&self) -> f32 {
        (self.scroll.pos / (look::SECTIONS_TOP - look::SECTION_AT)).clamp(0.0, 1.0)
    }
}

fn link_labels(set: HeroSet) -> Vec<&'static str> {
    let mut v = Vec::new();
    if set.go_show { v.push(words::go_to_show()) }
    if set.go_season { v.push(words::go_to_season()) }
    v
}

/// `Play`, `Resume from 1:02:33`, `Play S1 · E3`, `Resume S2 · E4`.
fn play_label(d: &Detail) -> String {
    if d.is_show {
        return next_episode(d).map_or_else(|| plx_os::i18n::msg::browse_detail_play().into(), |e| {
            let code = code(e.season, e.index);
            if e.resume_ms > 0 { words::resume_episode(&code) } else { words::play_episode(&code) }
        });
    }
    if plx_data::metadata::resume_ns(d.resume_ms, d.dur_ms) > 0 { words::resume_from(&plx_ui::fmt::clock(d.resume_ms)) }
    else { plx_os::i18n::msg::browse_detail_play().into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STOPS: Stops = Stops { full_trailer: false, no_playback: false };

    #[test]
    fn up_and_down_walk_the_hero_and_come_back_to_the_button_they_left() {
        let set = HeroSet { summary: true, go_show: true, go_season: true, subtitles: true, more: true, ..Default::default() };
        let go = |at, dir| step(set, at, dir, STOPS, HeroCtl::Subtitles);
        assert_eq!(go(HeroCtl::Subtitles, Dir::Up), Some(HeroCtl::GoToShow));
        assert_eq!(go(HeroCtl::GoToShow, Dir::Right), Some(HeroCtl::GoToSeason));
        assert_eq!(go(HeroCtl::GoToSeason, Dir::Up), Some(HeroCtl::Summary));
        assert_eq!(go(HeroCtl::Summary, Dir::Down), Some(HeroCtl::GoToShow));
        assert_eq!(go(HeroCtl::GoToShow, Dir::Down), Some(HeroCtl::Subtitles));
        assert_eq!(go(HeroCtl::Play, Dir::Down), None);
        assert_eq!(go(HeroCtl::More, Dir::Right), None);
    }

    #[test]
    fn the_activity_is_under_the_buttons() {
        let set = HeroSet { activity: true, more: true, ..Default::default() };
        assert_eq!(step(set, HeroCtl::More, Dir::Down, STOPS, HeroCtl::More), Some(HeroCtl::Activity));
        assert_eq!(step(set, HeroCtl::Activity, Dir::Up, STOPS, HeroCtl::More), Some(HeroCtl::More));
        assert_eq!(step(set, HeroCtl::Activity, Dir::Down, STOPS, HeroCtl::More), None, "on to the sections");
    }

    #[test]
    fn a_movie_with_one_audio_track_has_no_audio_button() {
        let (v, n) = row(HeroSet { subtitles: true, mark: PosterMark::Watched, ..Default::default() });
        assert_eq!(v[..n], [HeroCtl::Play, HeroCtl::Subtitles, HeroCtl::MarkUnwatched]);
    }

    #[test]
    fn a_resolution_wears_its_p() {
        assert_eq!((resolution("1080"), resolution("4k"), resolution("")), ("1080p".into(), "4K".into(), String::new()));
    }
}
