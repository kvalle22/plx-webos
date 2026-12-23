//! Switches for the Movies / TV Shows tabs and the grid (worker A): plx-tizen docs/LG-WORKERS.md.

/// The tab opens on our rows (Continue Watching, Recently Released, Recently Added, Recently Watched) and the
/// full grid is a page pushed from a pill above them, instead of the grid first and the server's hubs behind it.
///
/// So the two pages change places: `AppArg::Library` mounts the rows and `AppArg::LibraryRecommended` the grid.
pub const ROWS_FIRST: bool = true;

/// Where the bar of pills stands, on the rows page and on the grid (style.css `.lib-bar`).
pub const BAR_X: f32 = 86.4;
pub const BAR_Y: f32 = 156.6;
/// The right edge of the count, and so of the room the bar has (`.lib-count`), and the air kept before it.
pub const BAR_RIGHT: f32 = 1824.0;
pub const BAR_AIR: f32 = 16.0;
/// How much lower the first row stands while the pills are in view: the focus on a row takes them away.
pub const PILLS_BLOCK: f32 = 86.0;

/// The grid's posters start here, and nothing of theirs shows above `GRID_CLIP`: the bar stands still over
/// them (`.lib-viewport`).
pub const GRID_Y: f32 = 243.0;
pub const GRID_CLIP: f32 = 216.0;

/// The letters (`.jump`): the column's box, a letter's height, the air above the first and below the last.
pub const JUMP_X: f32 = 1856.0;
pub const JUMP_Y: f32 = 221.4;
pub const JUMP_W: f32 = 41.0;
pub const JUMP_H: f32 = 842.4;
pub const JUMP_PITCH: f32 = 29.2;
pub const JUMP_PAD: f32 = 8.6;

/// A menu's top edge, under its pill (`.dropdown`).
pub const MENU_Y: f32 = 221.4;

/// The least ratings offered, best first (`util.ts` RATING_THRESHOLDS).
pub const RATINGS: [u8; 5] = [9, 8, 7, 6, 5];

/// One of our sorts: Plex's field, our name for it in English and Spanish, and whether it starts descending.
pub struct Sort { pub key: &'static str, en: &'static str, es: &'static str, pub desc: bool }
/// In the Sort menu's order. A library that does not offer one (a TV library has no Duration) goes without.
pub const SORTS: [Sort; 9] = [
    Sort { key: "titleSort", en: "Title", es: "Título", desc: false },
    Sort { key: "originallyAvailableAt", en: "Release Date", es: "Fecha de estreno", desc: true },
    Sort { key: "rating", en: "Critic Rating", es: "Calificación de la crítica", desc: true },
    Sort { key: "audienceRating", en: "Audience Rating", es: "Calificación del público", desc: true },
    Sort { key: "duration", en: "Duration", es: "Duración", desc: true },
    Sort { key: "addedAt", en: "Date Added", es: "Fecha en que se agregó", desc: true },
    Sort { key: "lastViewedAt", en: "Date Viewed", es: "Fecha en que se vio", desc: true },
    Sort { key: "mediaHeight", en: "Resolution", es: "Resolución", desc: true },
    Sort { key: "random", en: "Randomly", es: "Aleatorio", desc: false },
];
impl Sort {
    pub fn label(&self) -> &'static str { words::pick(self.en, self.es) }
    /// Our sort for a field the server names, with or without the table before it (`show.titleSort`).
    pub fn of(key: &str) -> Option<&'static Sort> {
        let field = ["movie.", "show."].iter().find_map(|table| key.strip_prefix(table)).unwrap_or(key);
        SORTS.iter().find(|sort| sort.key == field)
    }
}

/// Two crossing arrows (the Samsung app's `ICON_SHUFFLE`).
pub const ICON_SHUFFLE: &str = r##"<svg viewBox="0 0 24 24"><path d="M16 3h5v5M4 20 21 3M21 16v5h-5M15 15l6 6M4 4l5 5" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

/// Our words for these pages, English and Spanish (plx-tizen `src/i18n-es.ts`).
pub mod words {
    pub(crate) fn pick(en: &'static str, es: &'static str) -> &'static str {
        if plx_os::i18n::current().language() == plx_os::i18n::Language::Es { es } else { en }
    }
    pub fn all_movies() -> &'static str { pick("All movies", "Todas las películas") }
    pub fn all_shows() -> &'static str { pick("All shows", "Todas las series") }
    pub fn sort() -> &'static str { pick("Sort", "Ordenar") }
    pub fn sort_by() -> &'static str { pick("Sort by", "Ordenar por") }
    pub fn filter() -> &'static str { pick("Filter", "Filtrar") }
    pub fn shuffle() -> &'static str { pick("Shuffle", "Aleatorio") }
    pub fn all() -> &'static str { pick("All", "Todo") }
    pub fn unwatched() -> &'static str { pick("Unwatched", "No vistas") }
    pub fn unwatched_only() -> &'static str { pick("Unwatched only", "Solo no vistas") }
    pub fn genre() -> &'static str { pick("Genre", "Género") }
    pub fn all_genres() -> &'static str { pick("All Genres", "Todos los géneros") }
    pub fn country() -> &'static str { pick("Country", "País") }
    pub fn all_countries() -> &'static str { pick("All Countries", "Todos los países") }
    pub fn language() -> &'static str { pick("Audio Language", "Idioma del audio") }
    pub fn all_languages() -> &'static str { pick("All Languages", "Todos los idiomas") }
    pub fn critic() -> &'static str { pick("Critic Rating", "Calificación de la crítica") }
    pub fn audience() -> &'static str { pick("Audience Rating", "Calificación del público") }
    pub fn critic_least(n: u8) -> String { format!("{} {n}+", pick("Critic", "Crítica")) }
    pub fn audience_least(n: u8) -> String { format!("{} {n}+", pick("Audience", "Público")) }
    pub fn nothing_matches() -> &'static std::ffi::CStr {
        if plx_os::i18n::current().language() == plx_os::i18n::Language::Es { c"Nada coincide con estos filtros." } else { c"Nothing matches these filters." }
    }
    /// `1204 films`, `1 film`, `87 shows`.
    pub fn count(n: i64, show: bool) -> String {
        let noun = match (show, n == 1) {
            (false, true) => pick("film", "película"),
            (false, false) => pick("films", "películas"),
            (true, true) => pick("show", "serie"),
            (true, false) => pick("shows", "series"),
        };
        format!("{n} {noun}")
    }
}
