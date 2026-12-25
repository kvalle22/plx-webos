//! **What's new**, once after an update (plx-tizen `src/whatsnew.ts`): what a viewer notices, one line each. A release adds
//! an edition on top with the next number; a TV shows every edition since the last one it showed (`PlxPrefs::news_seen`).
//! Our builds keep Plyn's version number, so the editions have numbers of their own.
use super::library::words::pick;

/// Off in tests, whose Home has never seen an edition.
pub const ON: bool = !cfg!(any(test, feature = "test-support"));

type Line = (&'static str, &'static str);
/// Newest first.
const EDITIONS: &[(u8, &[Line])] = &[
    (2, &[
        ("Watch together: on a title's page, under More. Friends join with the code, or you invite them there.",
         "Ver juntos: en la página de un título, en Más. Tus amigos se unen con el código, o los invitas ahí mismo."),
        ("Join watch together, in the menu of your picture: type the code from another TV or computer.",
         "Unirse a Ver juntos, en el menú de tu foto: escribe el código de otra TV o computadora."),
        ("Invites and the sessions you were in are the first row on Home.",
         "Las invitaciones y las sesiones en las que estuviste son la primera fila de Inicio."),
    ]),
    (1, &[
        ("Cancel on the Up Next card closes it, and the next episode still plays when this one ends.",
         "Cancelar en la tarjeta A continuación la cierra, y el siguiente episodio se reproduce igual al terminar."),
        ("The playback speed stays for the show's next episode.",
         "La velocidad de reproducción se mantiene en el siguiente episodio de la serie."),
        ("Playback speeds for 120 and 144 fps videos too.",
         "Velocidades de reproducción también para videos de 120 y 144 fps."),
        ("Hide spoilers also covers the player: the Up Next card and the Episodes row.",
         "Ocultar spoilers también cubre el reproductor: la tarjeta A continuación y la fila Episodios."),
    ]),
];

pub fn latest() -> u8 { EDITIONS[0].0 }

/// The lines of every edition after `seen`, newest first.
pub fn since(seen: u8) -> Vec<&'static str> {
    EDITIONS.iter().filter(|(n, _)| *n > seen).flat_map(|(_, lines)| lines.iter().map(|(en, es)| pick(en, es))).collect()
}

pub fn title() -> &'static std::ffi::CStr {
    if plx_os::i18n::current().language() == plx_os::i18n::Language::Es { c"Novedades de PlxTizen" } else { c"What's new in PlxTizen" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editions_run_down_and_only_the_unseen_ones_show() {
        assert!(EDITIONS.windows(2).all(|w| w[0].0 > w[1].0), "newest first, each its own number");
        assert_eq!(since(0).len(), EDITIONS.iter().map(|e| e.1.len()).sum::<usize>());
        assert!(since(latest()).is_empty());
    }
}
