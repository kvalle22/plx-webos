//! Switches for Search, the Watchlist tab and the person page (worker C): plx-tizen docs/LG-WORKERS.md,
//! docs/lg/C-inventory.md.
use crate::card_row::RowStyle;
use crate::{theme, Painter, Rect};
use plx_machine::machine::Measure;

/// The Watchlist tab as our plain grid: a count at the right, no title band, no Sort & Filter, no marks for
/// titles on no server (LG-WORKERS C3).
pub const WATCHLIST_PLAIN: bool = true;
/// Our Search page over Płyń's store and LG's keyboard (LG-WORKERS C1): the field as a box that stays while the
/// rows scroll under it, our messages, a title per row and small tiles.
pub const SEARCH_PAGE: bool = true;

/// Our person page (LG-WORKERS C4): the whole filmography on the page itself, with a switch for the server's titles.
pub const PERSON_PAGE: bool = true;

/// The switch's choice (our `castOnServer`), one for every person. The application sets it at boot from the stored
/// `session::PlxPrefs::cast_on_server`; the page sets it at once and asks for the write.
static CAST_ON_SERVER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn cast_on_server() -> bool { CAST_ON_SERVER.load(std::sync::atomic::Ordering::Relaxed) }
pub fn set_cast_on_server(on: bool) { CAST_ON_SERVER.store(on, std::sync::atomic::Ordering::Relaxed); }

/// Back from Search and the Watchlist focuses the Home tab, not where Home was left (LG-PLAN §3.11).
pub const BACK_TO_HOME_TAB: bool = true;

/// Our grid's posters (style.css `.ltile`, `library.ts`): six of 252x378 with 42 px between, 1.07 under focus,
/// rows 497 apart whichever has the focus.
pub const GRID_STYLE: RowStyle = RowStyle {
    w: 252.0,
    h: 378.0,
    gap: 42.24,
    radius: 10.8,
    focus_scale: 1.07,
    under_tile: 118.8,
    ..RowStyle::HOME
};
/// The first row's poster top...
pub const GRID_TOP: f32 = 243.0;
/// ...and the line the rows that went up are cut at (`.lib-viewport`).
pub const GRID_CUT: f32 = 216.0;
/// The count at the right end of the bar (`.lib-count`): its line's top, its size.
const COUNT_Y: f32 = 168.0;
const COUNT_SIZE: i32 = 25;
const SOFT: [f32; 4] = [1.0, 1.0, 1.0, 0.75];

pub fn draw_count(p: Painter, words: &str, measure: &dyn Measure) {
    let (run, w) = measure.fit_line_measured(words, f32::INFINITY, COUNT_SIZE, false);
    p.text(run.as_ptr(), crate::consts::SCR_W - crate::consts::MARGIN_X - w, COUNT_Y, COUNT_SIZE, SOFT, 0, 0);
}

/// A row's title over small tiles (`.srow-title`): `y` is its line's top, the tiles stand 53 below.
pub fn row_title(p: Painter, words: &std::ffi::CStr, x: f32, y: f32) {
    p.text(words.as_ptr(), x, y, 30, theme::TEXT_PRIMARY, 0, 1);
}
pub const ROW_TITLE_H: f32 = 53.0;
/// Air under a small-tile row, its two lines included, to the next row's title.
pub const ROW_FOOT: f32 = 81.0;

/// The focused poster's two lines in our grid (`.ltile-label`), centred under `tile` (its RESTING rect) and cut to it.
pub fn grid_label(p: Painter, tile: Rect, title: &str, sub: &str, measure: &dyn Measure) {
    for (text, size, dy, ink) in [(title, 29, 32.0, theme::TEXT_PRIMARY), (sub, 25, 71.0, SOFT)] {
        if text.is_empty() { continue; }
        let (run, w) = measure.fit_line_measured(text, tile.w, size, false);
        p.text(run.as_ptr(), tile.cx() - w * 0.5, tile.y + tile.h + dy, size, ink, 0, 0);
    }
}

/// Words Płyń's locales don't have: English, and the Samsung app's Spanish (`i18n-es.ts`).
pub mod words {
    fn es() -> bool { plx_os::i18n::current().language() == plx_os::i18n::Language::Es }
    pub fn search() -> &'static str { if es() { "Buscar" } else { "Search" } }
    pub fn type_to_search() -> &'static str { if es() { "Escribe para buscar en tus bibliotecas." } else { "Type to search your libraries." } }
    pub fn searching() -> &'static str { if es() { "Buscando…" } else { "Searching…" } }
    pub fn no_results(q: &str) -> String { if es() { format!("Sin resultados para “{q}”") } else { format!("No results for “{q}”") } }
    pub fn all_titles() -> &'static str { if es() { "Todos los títulos" } else { "All titles" } }
    pub fn only_on(server: &str) -> String { if es() { format!("Solo en {server}") } else { format!("Only on {server}") } }
    pub fn biography() -> &'static str { if es() { "Biografía" } else { "Biography" } }
    pub fn no_image() -> &'static str { if es() { "Imagen no disponible" } else { "Image not available" } }
    pub fn loading() -> &'static str { if es() { "Cargando…" } else { "Loading…" } }
    pub fn born(date: &str, age: Option<i32>) -> String {
        match (es(), age) {
            (false, Some(n)) => format!("Born {date} (age {n})"),
            (false, None) => format!("Born {date}"),
            (true, Some(n)) => format!("Nació el {date} ({n} años)"),
            (true, None) => format!("Nació el {date}"),
        }
    }
    pub fn died(date: &str, age: i32) -> String {
        if es() { format!("Falleció el {date} (a los {age} años)") } else { format!("Died {date} (aged {age})") }
    }
    pub fn in_library(n: usize) -> String { if es() { format!("{} en tu biblioteca", titles(n)) } else { format!("{} in your library", titles(n)) } }
    pub fn nothing_on(name: &str, server: &str) -> String {
        if es() { format!("No hay nada con {name} en {server}.") } else { format!("Nothing with {name} on {server}.") }
    }
    pub fn nothing_else(name: &str) -> String {
        if es() { format!("No hay nada más con {name} en tus bibliotecas.") } else { format!("Nothing else with {name} in your libraries.") }
    }
    /// `S1 · E3`, numbers plain (a season can be a year), `Specials · E3` for season 0 (`i18n.ts` epCode).
    pub fn episode_code(season: i32, episode: i32) -> String {
        match (es(), season) {
            (false, 0) => format!("Specials \u{b7} E{episode}"),
            (true, 0) => format!("Especiales \u{b7} E{episode}"),
            (false, s) => format!("S{s} \u{b7} E{episode}"),
            (true, s) => format!("T{s} \u{b7} E{episode}"),
        }
    }
    pub fn titles(n: usize) -> String {
        match (es(), n == 1) {
            (false, true) => format!("{n} title"),
            (false, false) => format!("{n} titles"),
            (true, true) => format!("{n} título"),
            (true, false) => format!("{n} títulos"),
        }
    }
}
