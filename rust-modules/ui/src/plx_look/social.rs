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
    pub fn join() -> &'static str { pick("Join watch together", "Unirse a Ver juntos") }
    pub fn copy() -> &'static str { pick("Enter the code from the other TV or computer.", "Escribe el código de la otra TV o computadora.") }
    pub fn room_copy() -> &'static str {
        pick("Everyone plays, pauses and skips together. Others join with the code.", "Todos reproducen, pausan y saltan juntos. Los demás se unen con el código.")
    }
    pub fn enter_code() -> &'static str { pick("Enter a code", "Escribir un código") }
    pub fn code_title() -> &'static str { pick("Enter the Watch together code", "Escribe el código de Ver juntos") }
    pub fn no_session() -> &'static str { pick("No session with that code.", "No hay ninguna sesión con ese código.") }
    pub fn unreachable() -> &'static str { pick("Couldn't reach the Watch together service.", "No se pudo conectar con el servicio de Ver juntos.") }
    pub fn waiting(name: &str) -> String { pick("Waiting for {name} to start…", "Esperando a que {name} empiece…").replace("{name}", name) }
    pub fn the_host() -> &'static str { pick("the host", "el anfitrión") }
    pub fn leave() -> &'static str { pick("Leave", "Salir") }
    pub fn ready() -> &'static str { pick("Ready", "Listo") }
    pub fn loading() -> &'static str { pick("Loading…", "Cargando…") }
    pub fn failed() -> &'static str { pick("Couldn't load", "No se pudo cargar") }
    pub fn keeps_time() -> &'static str { pick("Keeps the time", "Lleva el tiempo") }
    pub fn not_here() -> &'static str { pick("This title isn't on your servers", "Este título no está en tus servidores") }
    pub fn looking() -> &'static str { pick("Looking for it on your servers…", "Buscándolo en tus servidores…") }
    pub fn watch() -> &'static str { pick("Watch", "Ver") }
}
