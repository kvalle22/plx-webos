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
    pub friends_activity: bool,
    pub group_editions: bool,
}

impl PlxPrefs {
    pub const HERO_SECONDS: [u8; 6] = [5, 8, 10, 15, 20, 0];
    pub const BACKGROUNDS: [Option<u8>; 5] = [None, Some(0), Some(10), Some(25), Some(40)];

    /// Each field on its own: one this build cannot read costs only itself.
    fn read(v: &Value) -> Self {
        let d = Self::default();
        let flag = |key: &str, default| v.get(key).and_then(Value::as_bool).unwrap_or(default);
        let small = |key: &str| v.get(key).and_then(Value::as_u64).and_then(|n| u8::try_from(n).ok());
        Self {
            theme: v.get("theme").and_then(Value::as_str).map_or(d.theme, str::to_owned),
            hero_seconds: small("hero_seconds").filter(|s| Self::HERO_SECONDS.contains(s)).unwrap_or(d.hero_seconds),
            background: small("background").filter(|b| Self::BACKGROUNDS.contains(&Some(*b))),
            hide_spoilers: flag("hide_spoilers", d.hide_spoilers),
            watchlist: flag("watchlist", d.watchlist),
            friends_activity: flag("friends_activity", d.friends_activity),
            group_editions: flag("group_editions", d.group_editions),
        }
    }
}

impl Default for PlxPrefs {
    fn default() -> Self {
        Self { theme: "graphite".into(), hero_seconds: 8, background: None, hide_spoilers: false, watchlist: true, friends_activity: true, group_editions: true }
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
            "plx": { "theme": "ocean", "hero_seconds": 7, "background": 25, "watchlist": "no", "hide_spoilers": true }
        })).unwrap();
        assert_eq!(prefs.plx, PlxPrefs { theme: "ocean".into(), background: Some(25), hide_spoilers: true, ..PlxPrefs::default() });
        let garbage: Preferences = serde_json::from_value(serde_json::json!({ "plx": 3 })).unwrap();
        assert_eq!(garbage.plx, PlxPrefs::default());

        let kept = old.with_plx(prefs.plx.clone());
        let round: Session = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        assert_eq!(*round.plx(), prefs.plx);
    }
}
