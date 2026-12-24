//! **PlxTizen's own settings** (plx-tizen `src/prefs.ts`), the ones Płyń has no preference for. One
//! install-wide key, `plx`: like the Samsung app's, they are the television's, shared by every profile
//! and kept across sign-out. A screen reads them from its retained inputs, `inputs.session.plx()`.
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlxPrefs {
    /// `plx_ui::plx_look::themes` id.
    pub theme: String,
    /// How long a hero title stays before the next one; 0 never moves.
    pub hero_seconds: u8,
    /// The focused title's art behind Home's rows and the tabs, blurred by the server this much (0 is
    /// sharp); `None` is Off: the theme's gradient.
    pub background: Option<u8>,
    pub hide_spoilers: bool,
    /// The Watchlist tab, Home's row and the buttons.
    pub watchlist: bool,
    /// The person page's switch: only the titles this server has.
    pub cast_on_server: bool,
    pub friends_activity: bool,
    pub group_editions: bool,
    /// The last "What's new" edition this TV showed (`plx_ui::plx_look::news`).
    pub news_seen: u8,
    /// The language a title's audio starts in, and the one for a title without it: codes of [`PlxPrefs::LANGS`]. The first
    /// `""` leaves the choice to Plex; the second `""` is the file's own default.
    pub audio_lang: [String; 2],
    /// The same for anime; the first `""` is `audio_lang`'s.
    pub anime_lang: [String; 2],
    /// Subtitles, where either can also be `"off"`.
    pub sub_lang: [String; 2],
    /// Always at the top of a subtitle list; the others wait under "Other languages". None: the audio's own.
    pub first_langs: Vec<String>,
    /// Files whose audio (`a146768`, the part's number) or subtitle (`s...`) was picked by hand: the languages above leave
    /// those alone. Newest last.
    pub picked: Vec<String>,
}

impl PlxPrefs {
    pub const HERO_SECONDS: [u8; 6] = [5, 8, 10, 15, 20, 0];
    /// What a language setting can be, as the Samsung app has it (`src/langs.ts`): a pick is an index here.
    pub const LANGS: [&'static str; 12] = ["", "off", "en", "es", "fr", "de", "it", "pt", "ja", "ko", "zh", "ru"];
    pub const LANG_FROM: usize = 2;
    const PICKED_MAX: usize = 500;

    pub fn was_picked(&self, half: char, part: &str) -> bool {
        self.picked.iter().any(|p| p.strip_prefix(half) == Some(part))
    }
    pub fn mark_picked(&mut self, half: char, part: i64) {
        let entry = format!("{half}{part}");
        if self.picked.contains(&entry) { return; }
        self.picked.push(entry);
        let over = self.picked.len().saturating_sub(Self::PICKED_MAX);
        self.picked.drain(..over);
    }
    pub const BACKGROUNDS: [Option<u8>; 5] = [None, Some(0), Some(10), Some(25), Some(40)];

    /// Each field on its own: one this build cannot read costs only itself.
    fn read(v: &Value) -> Self {
        let d = Self::default();
        let flag = |key: &str, default| v.get(key).and_then(Value::as_bool).unwrap_or(default);
        let small = |key: &str| v.get(key).and_then(Value::as_u64).and_then(|n| u8::try_from(n).ok());
        let list = |key: &str| v.get(key).and_then(Value::as_array)
            .map(|l| l.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>());
        let pair = |key: &str| {
            let mut codes = list(key).unwrap_or_default().into_iter().map(|c| if Self::LANGS.contains(&c.as_str()) { c } else { String::new() });
            [codes.next().unwrap_or_default(), codes.next().unwrap_or_default()]
        };
        Self {
            theme: v.get("theme").and_then(Value::as_str).map_or(d.theme, str::to_owned),
            hero_seconds: small("hero_seconds").filter(|s| Self::HERO_SECONDS.contains(s)).unwrap_or(d.hero_seconds),
            background: small("background").filter(|b| Self::BACKGROUNDS.contains(&Some(*b))),
            hide_spoilers: flag("hide_spoilers", d.hide_spoilers),
            watchlist: flag("watchlist", d.watchlist),
            cast_on_server: flag("cast_on_server", d.cast_on_server),
            friends_activity: flag("friends_activity", d.friends_activity),
            group_editions: flag("group_editions", d.group_editions),
            news_seen: small("news_seen").unwrap_or_default(),
            audio_lang: pair("audio_lang"),
            anime_lang: pair("anime_lang"),
            sub_lang: pair("sub_lang"),
            first_langs: list("first_langs").unwrap_or(d.first_langs),
            picked: list("picked").unwrap_or_default(),
        }
    }
}

impl Default for PlxPrefs {
    fn default() -> Self {
        Self { theme: "graphite".into(), hero_seconds: 8, background: None, hide_spoilers: false, watchlist: true, cast_on_server: false, friends_activity: true, group_editions: true, news_seen: 0,
            audio_lang: Default::default(), anime_lang: Default::default(), sub_lang: Default::default(),
            first_langs: vec!["en".into(), "es".into()], picked: Vec::new() }
    }
}

pub(super) fn de_soft_plx<'de, D: Deserializer<'de>>(d: D) -> Result<PlxPrefs, D::Error> {
    Ok(Value::deserialize(d).map_or_else(|_| PlxPrefs::default(), |v| PlxPrefs::read(&v)))
}

pub(super) fn is_default_plx(p: &PlxPrefs) -> bool {
    *p == PlxPrefs::default()
}

#[cfg(test)]
mod tests {
    use super::super::{Preferences, Session};
    use super::*;

    #[test]
    fn old_files_load_and_a_bad_field_costs_only_itself() {
        let old: Session = serde_json::from_str("{}").unwrap();
        assert_eq!(*old.plx(), PlxPrefs::default());
        assert!(!serde_json::to_string(&old).unwrap().contains("plx"), "nothing chosen, nothing written");

        let prefs: Preferences = serde_json::from_value(serde_json::json!({
            "plx": { "theme": "ocean", "hero_seconds": 7, "background": 25, "watchlist": "no", "hide_spoilers": true, "cast_on_server": true }
        })).unwrap();
        assert_eq!(prefs.plx, PlxPrefs { theme: "ocean".into(), background: Some(25), hide_spoilers: true, cast_on_server: true, ..PlxPrefs::default() });
        let langs: Preferences = serde_json::from_value(serde_json::json!({
            "plx": { "audio_lang": ["ja", "en"], "sub_lang": ["xx"], "first_langs": [] }
        })).unwrap();
        assert_eq!((langs.plx.audio_lang, langs.plx.sub_lang, langs.plx.first_langs), (["ja".into(), "en".into()], Default::default(), vec![]));
        let mut picks = PlxPrefs::default();
        for part in 0..=PlxPrefs::PICKED_MAX as i64 { picks.mark_picked('a', part); }
        assert!(picks.was_picked('a', "500") && !picks.was_picked('s', "500") && !picks.was_picked('a', "0"), "the oldest goes");
        let garbage: Preferences = serde_json::from_value(serde_json::json!({ "plx": 3 })).unwrap();
        assert_eq!(garbage.plx, PlxPrefs::default());

        let kept = old.with_plx(prefs.plx.clone());
        let round: Session = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        assert_eq!(*round.plx(), prefs.plx);
    }
}
