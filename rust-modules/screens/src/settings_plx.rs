//! **PlxTizen's Settings root** (plx-tizen docs/LG-WORKERS.md D1; `src/main.ts` `showSettings`): the Samsung app's
//! rows in its order, each with its own description. Where Płyń has the preference the row writes that one; the rest
//! are `session::PlxPrefs`. Płyń's own playback options stand behind one row, "LG playback".
//!
//! The page itself (`super::RootPage`) stays Płyń's: this file only builds the form and answers a press.
use super::*;
use super::super::registry::PreferenceCmd;
use super::super::preferences::{lang_summary, on_top_summary};
use plx_appkit::skip_policy::MarkerPrefsView;
use plx_plex::plex::session::{MarkerSkipMode, NextEpisodeMode, NextEpisodeModePref, PlxPrefs};
use plx_ui::plx_look::setup::{self as look, words};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Id {
    Theme,
    Hero,
    Background,
    Editions,
    Autoplay,
    SkipIntros,
    Spoilers,
    Audio,
    Subtitles,
    SubtitleStyle,
    Friends,
    Watchlist,
    SubtitleMode,
    Forced,
    Anime,
    OnTop,
}

impl Id {
    pub(super) fn key(self) -> u32 {
        40 + self as u32
    }
    pub(super) fn a11y(self) -> &'static str {
        match self {
            Id::Theme => "theme",
            Id::Hero => "hero",
            Id::Background => "background",
            Id::Editions => "editions",
            Id::Autoplay => "autoplay",
            Id::SkipIntros => "skip_intros",
            Id::Spoilers => "spoilers",
            Id::Audio => "audio_language",
            Id::Subtitles => "subtitle_language",
            Id::SubtitleStyle => "subtitle_style",
            Id::Friends => "friends",
            Id::Watchlist => "watchlist",
            Id::SubtitleMode => "subtitle_mode",
            Id::Forced => "forced_subtitles",
            Id::Anime => "anime_language",
            Id::OnTop => "languages_on_top",
        }
    }
}

/// What our rows show, read from the retained inputs each tick: the page rebuilds when it moves.
#[derive(Clone, PartialEq, Default)]
pub(super) struct Values {
    plx: PlxPrefs,
    autoplay: bool,
    marker: MarkerPrefsView,
    /// The Plex account's audio language, subtitle language, subtitle mode and forced subtitles, once loaded.
    account: Option<[String; 4]>,
    subtitle_style: String,
    profile: String,
}

impl Values {
    pub(super) fn read(inputs: &crate::registry::ScreenInputs, marker: MarkerPrefsView, account: Option<[String; 4]>) -> Self {
        Self {
            plx: inputs.session.plx().clone(),
            autoplay: inputs.preference::<NextEpisodeModePref>() != NextEpisodeMode::Off,
            marker,
            account,
            subtitle_style: super::super::preferences::subtitle_summary(inputs),
            profile: inputs.session.account(inputs.profile.user.as_ref()).name.unwrap_or_default(),
        }
    }
    pub(super) fn write(&self, w: &mut Canon) {
        w.str(&format!("{:?}", self.plx)).bool(self.autoplay).u8(self.marker.intro.index());
    }
}

type Item = FormSection<RootId, Action, SettingsPage>;

/// Our rows. A section with nothing to show (signed out) goes with its header.
pub(super) fn form(inputs: &RootInputs, v: &Values, plaintext: Item) -> Form<RootId, Action, SettingsPage> {
    use plx_os::i18n::msg;
    let on = inputs.signed_in;
    let nav = |s: Item, id: Id, page: SettingsPage, title: &str, sub: &str, value: &str| {
        let row = Row::new(title).detail(sub).chevron(true);
        s.item(RootId::Plx(id), RowKind::Nav(page), Action::Door, if value.is_empty() { row } else { row.value(value) })
    };
    let toggle = |s: Item, show: bool, id: Id, title: &str, sub: &str, value: bool| {
        s.item_if(show, RootId::Plx(id), RowKind::Toggle, Action::Plx(id), Row::new(title).detail(sub).toggle(value))
    };
    let door = |s: Item, id: RootId, page: SettingsPage, title: &str, sub: &str, value: &str| {
        let row = Row::new(title).detail(sub).chevron(true);
        s.item(id, RowKind::Nav(page), Action::Door, if value.is_empty() { row } else { row.value(value) })
    };
    let section = |title: &str| FormSection::new(title.to_owned());

    let home = door(section(words::home()).visible(on), RootId::Favourites, SettingsPage::Favourites,
        words::home_screen(), words::home_screen_sub(), &words::libraries(inputs.library_count));

    let s = section(words::appearance());
    let s = nav(s, Id::Theme, SettingsPage::Picker(PickerKind::Theme), words::theme(), words::theme_sub(), words::theme_name(&v.plx.theme));
    let s = nav(s, Id::Hero, SettingsPage::Picker(PickerKind::HeroSeconds), words::hero(), words::hero_sub(), &words::every(v.plx.hero_seconds));
    let s = nav(s, Id::Background, SettingsPage::Picker(PickerKind::Background), words::background(), words::background_sub(), words::blur(v.plx.background));
    let appearance = toggle(s, look::EDITIONS_ROW, Id::Editions, words::editions(), words::editions_sub(), v.plx.group_editions);

    let s = toggle(section(words::playback()).visible(on), true, Id::Autoplay, words::autoplay(), words::autoplay_sub(), v.autoplay);
    let s = toggle(s, v.marker.intro_granted, Id::SkipIntros, words::skip_intros(), words::skip_intros_sub(), v.marker.intro == MarkerSkipMode::Automatic);
    let s = toggle(s, true, Id::Spoilers, words::spoilers(), words::spoilers_sub(), v.plx.hide_spoilers);
    let [_, _, mode, forced] = v.account.clone().unwrap_or_default();
    let lang = |s: Item, id: Id, first: PickerKind, title: &str, sub: &str| nav(s, id, SettingsPage::Picker(first), title, sub, &lang_summary(first, &v.plx));
    let s = lang(s, Id::Audio, PickerKind::AudioFirst, words::audio(), words::audio_sub());
    let s = lang(s, Id::Anime, PickerKind::AnimeFirst, words::anime(), words::anime_sub());
    let s = lang(s, Id::Subtitles, PickerKind::SubFirst, words::subtitles(), words::subtitles_sub());
    let s = nav(s, Id::OnTop, SettingsPage::Picker(PickerKind::LangsOnTop), words::on_top(), words::on_top_sub(), &on_top_summary(&v.plx));
    let playback = nav(s, Id::SubtitleStyle, SettingsPage::SubtitleStyle, words::subtitle_style(), words::subtitle_style_sub(), &v.subtitle_style);

    let s = toggle(section(words::social()).visible(on), look::FRIENDS_ROW, Id::Friends, words::friends(), words::friends_sub(), v.plx.friends_activity);
    let social = toggle(s, true, Id::Watchlist, words::watchlist(), words::watchlist_sub(), v.plx.watchlist);

    let profile = section(words::profile()).visible(on && inputs.multi_user).item(
        RootId::AutoSignIn, RowKind::Toggle, Action::AutoSignIn,
        Row::new(words::remember()).detail(words::remember_sub(&v.profile)).toggle(inputs.auto_sign_in));

    let language = door(section(words::language()), RootId::Language, SettingsPage::Language,
        words::language(), words::language_sub(), preference_name(inputs.language));

    let s = door(section(words::lg()), RootId::Playback, SettingsPage::Playback, words::lg_playback(), words::lg_playback_sub(), "");
    let s = if on {
        let s = nav(s, Id::SubtitleMode, SettingsPage::Picker(PickerKind::SubtitleMode), msg::settings_audio_subtitles(), msg::settings_audio_account_note(), &mode);
        nav(s, Id::Forced, SettingsPage::Picker(PickerKind::ForcedSubtitles), msg::settings_audio_forced_subtitles(), msg::settings_audio_account_note(), &forced)
    } else { s };
    let lg = s.item_if(on && inputs.resolution_offered, RootId::Resolution, RowKind::Nav(SettingsPage::Picker(PickerKind::UiResolution)), Action::Door,
        Row::new(msg::settings_resolution_title()).detail(msg::settings_resolution_detail())
            .value(super::super::preferences::resolution_label(inputs.resolution)).chevron(true));

    let s = door(section(words::system()), RootId::About, SettingsPage::About, words::about(), words::about_sub(), "");
    let s = door(s, RootId::Diagnostics, SettingsPage::Diagnostics, msg::settings_trace_section(), msg::settings_diagnostics_detail(),
        diagnostics::root_value(inputs.trace));
    let system = door(s, RootId::Legal, SettingsPage::Legal, msg::settings_legal_title(), msg::settings_legal_detail(), "");

    [home, appearance, playback, social, profile, language, lg, plaintext, system].into_iter().fold(Form::new(), Form::section)
}

/// OK on one of our switches: the opposite of what it shows, through the preference's own door.
pub(super) fn flip(id: Id, v: &Values, fx: &mut Effects<'_, InnerHost>) {
    // nothing waits for the receipt: the row follows the stored value (`Values::read`)
    let (reply, _) = std::sync::mpsc::channel();
    let plx = |change: fn(&mut PlxPrefs, u8), on: bool, reply| PreferenceCmd::Plx { change, value: u8::from(!on), reply };
    let cmd = match id {
        Id::Autoplay => PreferenceCmd::Choose(
            plx_media::route::Choice::NextEpisode(if v.autoplay { NextEpisodeMode::Off } else { NextEpisodeMode::Countdown }), reply),
        Id::SkipIntros => PreferenceCmd::ChooseMarker {
            kind: plx_data::metadata::MarkerKind::Intro,
            mode: if v.marker.intro == MarkerSkipMode::Automatic { MarkerSkipMode::Manual } else { MarkerSkipMode::Automatic },
            scope: v.marker.scope,
            reply,
        },
        Id::Editions => plx(|p, on| p.group_editions = on == 1, v.plx.group_editions, reply),
        Id::Spoilers => plx(|p, on| p.hide_spoilers = on == 1, v.plx.hide_spoilers, reply),
        Id::Friends => plx(|p, on| p.friends_activity = on == 1, v.plx.friends_activity, reply),
        Id::Watchlist => plx(|p, on| p.watchlist = on == 1, v.plx.watchlist, reply),
        Id::Theme | Id::Hero | Id::Background | Id::Audio | Id::Subtitles | Id::SubtitleStyle | Id::SubtitleMode | Id::Forced | Id::Anime | Id::OnTop => return,
    };
    fx.push(Fx::App(AppFx::Preferences(cmd)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use plx_ui::form::RowKeys;

    /// Our rows, in the Samsung app's order, each reachable by a key of its own.
    #[test]
    fn the_root_lists_our_rows_in_order() {
        let mut inputs = super::super::text_fit_tests::base_root_inputs();
        inputs.multi_user = true;
        inputs.resolution_offered = false;
        let marker = MarkerPrefsView { intro_granted: true, ..Default::default() };
        let mut table = FormTable::<RootId, Action, SettingsPage>::page(crate::registry::BAND);
        table.set(form(&inputs, &Values { marker, ..Values::default() }, plaintext_section(&inputs)), None);
        let rows = 0..table.table.n_rows() as usize;
        let names: Vec<_> = rows.clone().map(|i| table.a11y_name(i).unwrap()).collect();
        assert_eq!(names, ["favourites", "theme", "hero", "background", "editions", "autoplay", "skip_intros", "spoilers", "audio_language",
            "anime_language", "subtitle_language", "languages_on_top", "subtitle_style", "friends", "watchlist", "auto_sign_in", "language", "playback", "subtitle_mode",
            "forced_subtitles", "about", "diagnostics", "legal"]);
        let keys: std::collections::BTreeSet<u32> = rows.map(|i| table.key_at(i).unwrap().0).collect();
        assert_eq!(keys.len(), names.len(), "no two rows share a key");
    }
}
