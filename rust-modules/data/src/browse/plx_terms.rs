//! PlxTizen fork: the grid's filters Płyń has none for (plx-tizen `src/ui/library.ts`): Country, Audio
//! Language, Critic and Audience Rating, their value lists, and Shuffle.
//!
//! They are terms of the section's query like Unwatched and Genre, and live as long as the section does
//! (the saved view does not hold them).
use super::*;

/// The lists read for the Filter menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlxList { Countries, Languages }

/// One edit of these filters; `None` and 0 are "All".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlxEdit { Country(Option<String>), Language(Option<String>), Critic(u8), Audience(u8) }

#[derive(Clone, Default)]
pub struct PlxTerms {
    pub country: Option<GenreEntry>,
    pub language: Option<GenreEntry>,
    /// The least rating shown, 0 for any.
    pub critic: u8,
    pub audience: u8,
    /// The values to choose from; `None` until read.
    pub countries: Option<Arc<Vec<GenreEntry>>>,
    pub languages: Option<Arc<Vec<GenreEntry>>>,
    /// The last shuffled play queue the server made: a count of them, its id, its first title's rating key.
    pub shuffled: Option<(u32, i64, String)>,
}

impl PlxTerms {
    pub fn any(&self) -> bool { self.country.is_some() || self.language.is_some() || self.critic > 0 || self.audience > 0 }

    /// The wire terms. Plex keeps the audio language on episodes, and reads `>>` out of the key.
    pub(super) fn push(&self, kind: SecKind, filters: &mut Vec<(String, String)>) {
        let mut add = |key: &str, value: String| filters.push((key.to_owned(), value));
        if let Some(country) = &self.country { add("country", country.id.clone()); }
        if let Some(language) = &self.language {
            add(if kind == SecKind::Show { "episode.audioLanguage" } else { "audioLanguage" }, language.id.clone());
        }
        if self.critic > 0 { add("rating%3E%3E", self.critic.to_string()); }
        if self.audience > 0 { add("audienceRating%3E%3E", self.audience.to_string()); }
    }

    /// Moves with every change of a term, 0 with none: what the letter counts are keyed by beside Unwatched and Genre.
    pub(super) fn stamp(&self) -> u32 {
        use std::hash::{Hash, Hasher};
        if !self.any() { return 0; }
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.country.as_ref().map(|c| &c.id), self.language.as_ref().map(|l| &l.id), self.critic, self.audience).hash(&mut h);
        h.finish() as u32
    }

    /// Take `edit`; false when it names a value the list does not have.
    pub(super) fn set(&mut self, edit: PlxEdit) -> bool {
        let find = |list: &Option<Arc<Vec<GenreEntry>>>, id: &str| list.as_ref().and_then(|list| list.iter().find(|entry| entry.id == id).cloned());
        match edit {
            PlxEdit::Critic(n) => self.critic = n,
            PlxEdit::Audience(n) => self.audience = n,
            PlxEdit::Country(None) => self.country = None,
            PlxEdit::Language(None) => self.language = None,
            PlxEdit::Country(Some(id)) => match find(&self.countries, &id) { None => return false, found => self.country = found },
            PlxEdit::Language(Some(id)) => match find(&self.languages, &id) { None => return false, found => self.language = found },
        }
        true
    }
}

/// A TV library lists only its episodes' Date Added, but orders its shows by their own as well.
pub(super) fn with_date_added(mut sorts: Vec<SortEntry>) -> Vec<SortEntry> {
    if !sorts.is_empty() && !sorts.iter().any(|sort| matches!(sort.key.as_str(), "addedAt" | "show.addedAt" | "movie.addedAt")) {
        sorts.push(SortEntry { key: "addedAt".into(), desc_key: String::new(), title: "Date Added".into(), default_desc: true });
    }
    sorts
}

/// Alphabetical by the name shown (Plex's own order is by id or by count).
fn by_title(mut list: Vec<GenreEntry>) -> Vec<GenreEntry> {
    list.sort_by_cached_key(|entry| entry.title.to_lowercase());
    list
}

/// Plex names countries officially; the menu shows the everyday name.
pub(super) fn countries(list: Vec<GenreEntry>) -> Vec<GenreEntry> {
    by_title(list.into_iter().map(|entry| GenreEntry { title: match entry.title.as_str() {
        "Republic of Korea" => "Korea".into(),
        "Bolivarian Republic of Venezuela" => "Venezuela".into(),
        "United States of America" => "United States".into(),
        _ => entry.title,
    }, id: entry.id }).collect())
}

/// One entry per language: Plex lists a language once per region tag (es, es-419, es-ES) and each matches only
/// its own tracks, so the entry's key is every variant, comma-joined ("any of").
pub(super) fn languages(list: Vec<GenreEntry>) -> Vec<GenreEntry> {
    let mut merged: Vec<(String, GenreEntry)> = Vec::new();
    for entry in list {
        let lang = entry.id.split('-').next().unwrap_or_default().to_owned();
        match merged.iter_mut().find(|(code, _)| *code == lang) {
            None => merged.push((lang, entry)),
            Some((_, whole)) => {
                // the plain tag's name, not a regional one
                if entry.id == lang { whole.title = entry.title; }
                whole.id = format!("{},{}", whole.id, entry.id);
            }
        }
    }
    by_title(merged.into_iter().map(|(_, entry)| entry).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, title: &str) -> GenreEntry { GenreEntry { id: id.into(), title: title.into() } }

    #[test]
    fn regional_tags_are_one_language_and_countries_go_by_their_everyday_name() {
        let got = languages(vec![entry("es-419", "Español (Latinoamérica)"), entry("en", "English"), entry("es", "Español"), entry("es-ES", "Español (España)")]);
        let got: Vec<_> = got.iter().map(|e| (e.id.as_str(), e.title.as_str())).collect();
        assert_eq!(got, [("en", "English"), ("es-419,es,es-ES", "Español")]);
        let got = countries(vec![entry("9", "United States of America"), entry("7", "Republic of Korea")]);
        assert_eq!(got.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["Korea", "United States"]);
    }

    #[test]
    fn a_show_asks_for_its_episodes_language_and_a_choice_moves_the_stamp() {
        let mut terms = PlxTerms { languages: Some(Arc::new(vec![entry("en", "English")])), ..Default::default() };
        assert_eq!(terms.stamp(), 0);
        assert!(!terms.set(PlxEdit::Language(Some("xx".into()))));
        assert!(terms.set(PlxEdit::Language(Some("en".into()))) && terms.set(PlxEdit::Critic(7)));
        let wire = |kind| { let mut out = Vec::new(); terms.push(kind, &mut out); out };
        assert_eq!(wire(SecKind::Show), [("episode.audioLanguage".to_owned(), "en".to_owned()), ("rating%3E%3E".into(), "7".into())]);
        assert_eq!(wire(SecKind::Movie)[0].0, "audioLanguage");
        assert_ne!(terms.stamp(), 0);
    }
}
