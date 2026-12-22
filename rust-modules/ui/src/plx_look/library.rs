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

/// Two crossing arrows (the Samsung app's `ICON_SHUFFLE`).
pub const ICON_SHUFFLE: &str = r##"<svg viewBox="0 0 24 24"><path d="M16 3h5v5M4 20 21 3M21 16v5h-5M15 15l6 6M4 4l5 5" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

/// Our words for these pages, English and Spanish (plx-tizen `src/i18n-es.ts`).
pub mod words {
    fn pick(en: &'static str, es: &'static str) -> &'static str {
        if plx_os::i18n::current().language() == plx_os::i18n::Language::Es { es } else { en }
    }
    pub fn all_movies() -> &'static str { pick("All movies", "Todas las películas") }
    pub fn all_shows() -> &'static str { pick("All shows", "Todas las series") }
}
