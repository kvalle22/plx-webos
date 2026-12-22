//! PlxTizen fork: **Settings' audio and subtitle languages choose a title's tracks** (plx-tizen `src/langs.ts`,
//! `main.ts` `applyLangPrefs`). Done once, where the server's streams become ours: the choice is written on the
//! `selected` flags every later reader already goes by (the title page, the picker before playback, the plan), and the
//! streams it governed say so ([`Stream::by_setting`]). A track picked by hand for this file is left alone.
use super::*;

/// The settings as stored now, and whether this title is anime (which can have an audio language of its own).
pub(super) struct Languages { prefs: std::sync::Arc<plx_plex::plex::session::Session>, anime: bool }

impl Languages {
    /// `genres`: the title's own, or its show's. `None` when nothing is set, which leaves Plex's choice.
    pub(super) fn of(sid: plx_plex::plex::ServerId, it: &plx_plex::plex::Metadata, genres: &[String]) -> Option<Self> {
        let prefs = plx_plex::plex::session::peek();
        let p = prefs.plx();
        if [&p.audio_lang[0], &p.anime_lang[0], &p.sub_lang[0]].iter().all(|l| l.is_empty()) { return None; }
        let anime = !p.anime_lang[0].is_empty() && (is_anime(&it.library_section_title)
            || it.genre.iter().any(|g| is_anime(&g.tag)) || genres.iter().any(|g| is_anime(g))
            || show_is_anime(sid, &it.grandparent_rating_key));
        Some(Self { prefs, anime })
    }
    /// Choose among one file's tracks. `part`: its key, `/library/parts/{id}/...`.
    pub(super) fn choose(&self, part: &str, audio: &mut [Stream], subs: &mut [Stream]) {
        let p = self.prefs.plx();
        let part = part.strip_prefix("/library/parts/").and_then(|t| t.split('/').next()).unwrap_or_default();
        let [want, then] = if self.anime { &p.anime_lang } else { &p.audio_lang };
        if !want.is_empty() && !p.was_picked('a', part) { take(audio, pick_audio(audio, want, then)); }
        let [want, then] = &p.sub_lang;
        if !want.is_empty() && !p.was_picked('s', part) { take(subs, pick_subtitle(subs, want, then)); }
    }
}

fn take(streams: &mut [Stream], chosen: Option<usize>) {
    for (i, s) in streams.iter_mut().enumerate() { (s.selected, s.by_setting) = (Some(i) == chosen, true); }
}

/// "Anime", "Animes", "Animé": "Animation" alone isn't.
fn is_anime(name: &str) -> bool {
    name.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).any(|w| matches!(w.as_str(), "anime" | "animes" | "animé" | "animés"))
}

/// An episode's own metadata has no genres: its show's, asked once each while the app is open. Worker thread.
fn show_is_anime(sid: plx_plex::plex::ServerId, show: &str) -> bool {
    use std::{collections::HashMap, sync::Mutex};
    static KNOWN: Mutex<Option<HashMap<(u16, String), bool>>> = Mutex::new(None);
    if show.is_empty() { return false; }
    let key = (sid.raw(), show.to_owned());
    if let Some(known) = KNOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&key)) { return *known; }
    let Some(it) = plx_plex::plex::client_for(sid).and_then(|c| c.metadata_background(show)) else { return false };
    let anime = is_anime(&it.library_section_title) || it.genre.iter().any(|g| is_anime(&g.tag));
    KNOWN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(key, anime);
    anime
}

/// The first in the wanted language, then in the second choice (a commentary or a described track only when there is no
/// other), else the file's own default, else its first.
fn pick_audio(audio: &[Stream], want: &str, then: &str) -> Option<usize> {
    let plain = |s: &Stream| !s.ad && !track_label::is_commentary(&s.title);
    [want, then].into_iter().filter(|l| !l.is_empty()).find_map(|l| {
        let of = |s: &Stream| lang_matches(l, &s.lang_code);
        audio.iter().position(|s| of(s) && plain(s)).or_else(|| audio.iter().position(of))
    }).or_else(|| audio.iter().position(|s| s.default)).or((!audio.is_empty()).then_some(0))
}

/// `None` is no subtitles. Neither language there: the file's default one, or none.
fn pick_subtitle(subs: &[Stream], want: &str, then: &str) -> Option<usize> {
    if want == "off" { return None; }
    best_subtitle(subs, want).or_else(|| match then {
        "off" => None,
        _ => (!then.is_empty()).then(|| best_subtitle(subs, then)).flatten().or_else(|| subs.iter().position(|s| s.default && usable(s))),
    })
}

/// A sidecar the app can't draw (pictures in a file of their own) would need the server to convert the film.
fn usable(s: &Stream) -> bool { !s.external || s.sidecar_renderable() }

/// The whole dialogue before a forced or signs-only track and before a commentary, then text before pictures, then one
/// that isn't for the hard of hearing; the first of equals.
fn best_subtitle(subs: &[Stream], lang: &str) -> Option<usize> {
    let score = |s: &Stream| {
        let traits = sub_layout::sub_traits(s);
        let picture = matches!(s.codec.to_ascii_lowercase().as_str(), "pgs" | "hdmv_pgs_subtitle" | "vobsub" | "dvd_subtitle" | "dvb_subtitle" | "dvb_teletext");
        8 * u8::from(!traits.commentary) + 4 * u8::from(!(traits.forced || partial(&s.title))) + 2 * u8::from(!picture) + u8::from(!traits.sdh)
    };
    (0..subs.len()).filter(|&i| lang_matches(lang, &subs[i].lang_code) && usable(&subs[i]))
        .max_by_key(|&i| (score(&subs[i]), std::cmp::Reverse(i)))
}

/// A track that says by its name that it's only part of the dialogue ("Signs & Songs", "Forzados").
fn partial(title: &str) -> bool {
    title.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase)
        .any(|w| matches!(w.as_str(), "sign" | "signs" | "songs" | "carteles" | "letreros" | "forzado" | "forzados" | "forzadas"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(lang: &str, codec: &str, title: &str) -> Stream {
        Stream { lang_code: lang.into(), codec: codec.into(), title: title.into(), ..Default::default() }
    }

    #[test]
    fn audio_goes_first_choice_second_choice_then_the_files_own() {
        let mut a = vec![s("eng", "ac3", "Commentary"), s("jpn", "aac", ""), s("eng", "ac3", ""), s("fre", "ac3", "")];
        a[1].default = true;
        assert_eq!(pick_audio(&a, "en", ""), Some(2), "not the commentary");
        assert_eq!(pick_audio(&a, "es", "fr"), Some(3));
        assert_eq!(pick_audio(&a, "es", "de"), Some(1), "neither: the default");
        assert_eq!(pick_audio(&a[..1], "en", ""), Some(0), "the only English one");
        assert_eq!(pick_audio(&[], "en", ""), None);
    }

    #[test]
    fn subtitles_prefer_whole_dialogue_and_text_then_the_second_choice() {
        let mut t = vec![s("spa", "srt", "[Forzados]"), s("spa", "pgs", "Completo"), s("spa", "srt", ""), s("eng", "srt", "Signs & Songs"), s("eng", "pgs", "")];
        assert_eq!(pick_subtitle(&t, "es", ""), Some(2));
        assert_eq!(pick_subtitle(&t, "en", ""), Some(4), "pictures of everything over text of the signs");
        assert_eq!(pick_subtitle(&t, "fr", "es"), Some(2));
        assert_eq!(pick_subtitle(&t, "off", "es"), None);
        assert_eq!(pick_subtitle(&t, "fr", ""), None);
        t[4].default = true;
        assert_eq!(pick_subtitle(&t, "fr", ""), Some(4));
        assert_eq!(pick_subtitle(&t, "fr", "off"), None);
        t[2].external = true; // a sidecar with no key can't be fetched
        assert_eq!(pick_subtitle(&t, "es", ""), Some(1));
    }

    #[test]
    fn anime_is_a_word_of_its_own() {
        assert!(is_anime("Anime") && is_anime("My Animes") && is_anime("Animé"));
        assert!(!is_anime("Animation") && !is_anime(""));
    }
}
