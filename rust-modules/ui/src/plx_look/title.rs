//! Switches for the title page, seasons and titles on no server (worker B): plx-tizen docs/LG-WORKERS.md.
//! The numbers are our stylesheet's TV rules in px (plx-tizen `docs/lg/px-B-title.txt`).

/// The hero is ours (plx-tizen `src/ui/detail.ts`): it hangs from the bottom of the screen, the scores are marks without
/// words, the summary takes focus, an episode has its two links, the buttons are Play, Audio, Subtitles, watched and ⋯,
/// and only the focused one shows its words. Back below it returns to the buttons first.
pub const HERO: bool = true;
/// Under the hero, our sections in our order: season posters, cast, extras, related, information. The episode strip,
/// the collection shelf and the About card are not on this page.
pub const SECTIONS: bool = true;
/// A season opens our own page (`src/ui/season.ts`): pills over a vertical list of its episodes.
pub const SEASONS: bool = true;
/// The Track information sheet never shows where the file lives.
pub const TRACKS_NO_PATH: bool = true;
/// A title on no server gets our title page: ratings, credits and "Watch from these locations".
pub const CATALOG: bool = true;

/// Where the hero's column ends: 93vh less 4vh.
pub const HERO_FOOT: f32 = 961.2;
/// Where the first section starts under the hero (93vh).
pub const SECTIONS_TOP: f32 = 1004.4;
/// Room kept under the buttons for the friends' activity line (worker F).
pub const ACTIVITY_H: f32 = 82.1;
/// The hero's text column.
pub const TEXT_W: f32 = 998.4;
pub const LOGO_W: f32 = 576.0;
pub const LOGO_H: f32 = 162.0;
/// A focused section's title stops here (14vh).
pub const SECTION_AT: f32 = 151.2;

/// The accent of our app (`style.css`): a watched button's check.
pub const AMBER: [f32; 4] = [0.898, 0.627, 0.051, 1.0];
/// A focused button, link or pill, and the ink on it.
pub const FOCUS_FILL: [f32; 4] = [0.945, 0.925, 0.914, 1.0];
pub const FOCUS_INK: [f32; 4] = [0.067, 0.067, 0.067, 1.0];

/// Our words, where Płyń's locales have none (Spanish from plx-tizen `src/i18n-es.ts`).
pub mod words {
    fn es() -> bool { plx_os::i18n::current().language() == plx_os::i18n::Language::Es }
    fn pick(en: &'static str, es_: &'static str) -> &'static str { if es() { es_ } else { en } }

    pub fn resume_from(time: &str) -> String { format!("{} {time}", pick("Resume from", "Reanudar desde")) }
    pub fn play_episode(code: &str) -> String { format!("{} {code}", pick("Play", "Reproducir")) }
    pub fn resume_episode(code: &str) -> String { format!("{} {code}", pick("Resume", "Reanudar")) }
    pub fn audio(name: &str) -> String { format!("Audio: {name}") }
    pub fn subtitles(name: &str) -> String { format!("{}: {name}", pick("Subtitles", "Subtítulos")) }
    pub fn mark_watched() -> &'static str { pick("Mark as watched", "Marcar como visto") }
    pub fn mark_unwatched() -> &'static str { pick("Mark as unwatched", "Marcar como no visto") }
    pub fn more() -> &'static str { pick("More", "Más") }
    pub fn go_to_show() -> &'static str { pick("Go to Show", "Ir a la serie") }
    pub fn go_to_season() -> &'static str { pick("Go to Season", "Ir a la temporada") }
    pub fn play_from_start() -> &'static str { pick("Play from start", "Reproducir desde el inicio") }
    pub fn directed_by(names: &str) -> String { format!("{} {names}", pick("Directed by", "Dirigida por")) }
    pub fn starring(names: &str) -> String { format!("{} {names}", pick("Starring", "Protagonizada por")) }
    pub fn direct_play() -> &'static str { pick("Direct Play", "Reproducción directa") }
    pub fn seasons() -> &'static str { pick("Seasons", "Temporadas") }
    pub fn extras() -> &'static str { pick("Trailers & Extras", "Tráileres y extras") }
    pub fn watched_of(w: i64, n: i64) -> String { if es() { format!("{w} de {n} vistos") } else { format!("{w} of {n} watched") } }
    pub fn runtime(ms: i64) -> String {
        let min = (ms + 30_000) / 60_000;
        match (min / 60, min % 60) {
            (0, m) => format!("{m} min"),
            (h, m) => format!("{h} {} {m} min", pick("hr", "h")),
        }
    }
    pub fn shuffle() -> &'static str { pick("Shuffle", "Aleatorio") }
    pub fn no_episodes() -> &'static str { pick("No episodes", "Sin episodios") }
    pub fn loading() -> &'static str { pick("Loading…", "Cargando…") }
    pub fn specials_episode(index: i64) -> String { format!("{} · E{index}", pick("Specials", "Especiales")) }
    pub fn locations() -> &'static str { pick("Watch from these locations", "Ver en estos lugares") }
    pub fn no_locations() -> &'static str {
        pick("There are no locations currently available for this title.", "Por ahora este título no está disponible en ningún lugar.")
    }
    pub fn available() -> &'static str { pick("Available", "Disponible") }
    /// How a service offers a title (`main.ts` `OFFERS`); a kind we don't know is said as it came.
    pub fn offer(kind: &str) -> &str {
        match kind {
            "subscription" => pick("Subscription", "Suscripción"),
            "buy" => pick("Buy", "Comprar"),
            "rent" => pick("Rent", "Alquilar"),
            "free" => pick("Free", "Gratis"),
            "ads" => pick("Free with ads", "Gratis con anuncios"),
            other => other,
        }
    }

    /// `1 Nov 2002` from Plex's `2002-11-01`; nothing for a date we can't read.
    pub fn date(iso: &str) -> String {
        const EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        const ES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];
        let mut parts = iso.splitn(3, '-');
        let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else { return String::new() };
        let (Ok(m), Ok(d)) = (m.parse::<usize>(), d.get(..2).unwrap_or(d).parse::<u32>()) else { return String::new() };
        let Some(name) = m.checked_sub(1).and_then(|i| if es() { ES } else { EN }.get(i).copied()) else { return String::new() };
        format!("{d} {name} {y}")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn dates_and_runtimes_read_like_the_samsung_app() {
            assert_eq!(date("2002-11-01"), "1 Nov 2002");
            assert_eq!(date("2002"), "");
            assert_eq!(date("2002-13-01"), "");
            assert_eq!(runtime(6_780_000), "1 hr 53 min");
            assert_eq!(runtime(2_880_000), "48 min");
        }
    }
}
