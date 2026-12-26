//! Switches for Watch together, Your profile and notes (worker F): plx-tizen docs/LG-WORKERS.md.

/// Watch together is ours, on our relay with the Samsung, Windows and Android apps (`src/app/plx_together.rs`), behind the pages and
/// the player doors of Płyń's Watch Party, which stays off. Off in tests, which grade Płyń's.
/// Off too in a build that was not given our relay's address.
pub const TOGETHER: bool = !cfg!(any(test, feature = "test-support")) && !RELAY.is_empty();

/// Our relay (`wss://…`), from the build's `PLX_TOGETHER_RELAY`: this repo is public and the relay takes whoever knows its address.
pub const RELAY: &str = match option_env!("PLX_TOGETHER_RELAY") { Some(url) => url, None => "" };

/// The Samsung app's words (`main.ts`, `i18n-es.ts`).
pub mod words {
    use crate::plx_look::library::words::pick;
    pub fn title() -> &'static str { pick("Watch together", "Ver juntos") }
    pub fn title_c() -> &'static std::ffi::CStr {
        if plx_os::i18n::current().language() == plx_os::i18n::Language::Es { c"Ver juntos" } else { c"Watch together" }
    }
    pub fn join() -> &'static str { pick("Join watch together", "Unirse a Ver juntos") }
    pub fn copy() -> &'static str { pick("Enter the code from the other TV or computer.", "Escribe el código de la otra TV o computadora.") }
    pub fn enter_code() -> &'static str { pick("Enter a code", "Escribir un código") }
    pub fn code_title() -> &'static str { pick("Enter the Watch together code", "Escribe el código de Ver juntos") }
    pub fn no_session() -> &'static str { pick("No session with that code.", "No hay ninguna sesión con ese código.") }
    pub fn unreachable() -> &'static str { pick("Couldn't reach the Watch together service.", "No se pudo conectar con el servicio de Ver juntos.") }
    pub fn waiting(name: &str) -> String { pick("Waiting for {name} to start…", "Esperando a que {name} empiece…").replace("{name}", name) }
    pub fn the_host() -> &'static str { pick("the host", "el anfitrión") }
    pub fn leave() -> &'static str { pick("Leave", "Salir") }
    pub fn ready() -> &'static str { pick("Ready", "Listo") }
    pub fn loading() -> &'static str { pick("Loading…", "Cargando…") }
    pub fn connecting() -> &'static str { pick("Connecting…", "Conectando…") }
    pub fn buffering(pct: i64) -> String { pick("Buffering… {p}%", "Cargando búfer… {p}%").replace("{p}", &pct.to_string()) }
    pub fn failed() -> &'static str { pick("Couldn't load", "No cargó") }
    pub fn back_leaves() -> &'static str { pick("Press Back to leave", "Pulsa Atrás para salir") }
    pub fn search_again() -> &'static str { pick("Search again", "Buscar de nuevo") }
    pub fn keeps_time() -> &'static str { pick("Keeps the time", "Lleva el tiempo") }
    pub fn not_on_servers(title: &str) -> String { pick("{title} isn't on your servers.", "{title} no está en tus servidores.").replace("{title}", title) }
    pub fn invite_copy(title: &str) -> String {
        pick("Invite someone to watch {title} with you. It shows on their Home screen.", "Invita a alguien a ver {title} contigo. Aparecerá en su pantalla de inicio.").replace("{title}", title)
    }
    pub fn not_here() -> &'static str { pick("This title isn't on your servers", "Este título no está en tus servidores") }
    pub fn watch() -> &'static str { pick("Watch", "Ver") }
    pub fn start() -> &'static str { pick("Start", "Empezar") }
    pub fn lobby_copy() -> &'static str {
        pick("On the other TV or computer: profile menu \u{2192} Join watch together, then enter this code.",
            "En la otra TV o computadora: menú del perfil \u{2192} Unirse a Ver juntos, y escribe este código.")
    }
    pub fn starting() -> &'static str { pick("Starting…", "Empezando…") }
    pub fn list_copy() -> &'static str {
        pick("Sessions you were invited to or have been in. Pick one to join, or enter a code.", "Sesiones a las que te invitaron o en las que estuviste. Elige una o escribe un código.")
    }
    pub fn invite_section() -> &'static str { pick("Invite friends", "Invitar amigos") }
    pub fn invite() -> &'static str { pick("Invite", "Invitar") }
    pub fn in_the_room() -> &'static str { pick("In the room", "En la sala") }
    pub fn invited() -> &'static str { pick("Invited \u{2713}", "Invitado \u{2713}") }
    pub fn home_profile() -> &'static str { pick("Plex Home", "Plex Home") }
    pub fn friend() -> &'static str { pick("Plex friend", "Amigo de Plex") }
    pub fn no_friends() -> &'static str { pick("No Plex friends to invite yet.", "Aún no tienes amigos de Plex para invitar.") }
    pub fn invited_to(name: &str, title: &str) -> String {
        pick("{name} invited you to watch {title}", "{name} te invitó a ver {title}").replace("{name}", name).replace("{title}", title)
    }
    pub fn invited_you(name: &str) -> String { pick("{name} invited you", "{name} te invitó").replace("{name}", name) }
    pub fn watching(n: usize) -> String { pick("{n} watching", "{n} viendo").replace("{n}", &n.to_string()) }
    pub fn rejoin() -> &'static str { pick("Rejoin", "Volver a unirse") }
}

/// A guest's lobby stands over the player that loads the room's title behind it (`src/app/plx_together.rs`): nothing below it is seen or
/// takes a key.
pub mod cover {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ON: AtomicBool = AtomicBool::new(false);
    pub fn on() -> bool { ON.load(Ordering::Relaxed) }
    /// Answers whether that is a change.
    pub fn set(on: bool) -> bool { ON.swap(on, Ordering::Relaxed) != on }
}
