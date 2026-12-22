//! Switches for Settings, the themes, sign-in, profiles and the first run (worker D): plx-tizen docs/LG-WORKERS.md.
//! The sizes are the Samsung app's (`src/style.css` `.settings*`, `.profiles`, `.pin`, `.login`) at 1920x1080.

/// Every Settings page as ours: a 461 px column with the title and a description, and rows with their
/// own description, a switch, a value or a ›, over the theme's gradient. Reads in `table.rs` (a
/// `TableView::page`), `route_screen.rs` and `table_screen.rs`.
pub const PAGES: bool = true;
/// Our rows in our order on the Settings root, with Płyń's own behind "LG playback" (LG-WORKERS D1).
pub const ROOT_ROWS: bool = true;

/// "Group editions" and "Friends' activity" are stored (`session::PlxPrefs`), but nothing reads them on LG yet: whoever
/// builds the grouping (the grid and the title page) or the activity line turns their row on.
pub const EDITIONS_ROW: bool = false;
pub const FRIENDS_ROW: bool = false;

/// Płyń's privacy questions, its sign-in reports and its update check (it would install stock Płyń). This build
/// sends nothing: no for both questions is recorded without asking.
pub const REPORTS: bool = false;
pub const UPDATES: bool = false;
/// Sign-in, "Who's watching?" and the PIN pad laid out like ours.
pub const SIGN_IN: bool = true;

/// The page: where the left column and the rows stand.
pub const PAGE_X: f32 = 134.4;
pub const PAGE_Y: f32 = 129.6;
pub const SIDE_W: f32 = 460.8;
pub const COLUMN_GAP: f32 = 96.0;
pub const PAGE_RIGHT: f32 = 96.0;
pub const TITLE_SIZE: i32 = 76;
/// A title with a word that does not fit the column at [`TITLE_SIZE`] ("Configuración").
pub const TITLE_SIZE_LONG: i32 = 56;
pub const TITLE_LEADING: f32 = 1.15;
pub const TITLE_GAP: f32 = 54.0;
pub const COPY_SIZE: i32 = 28;
pub const COPY_LEADING: f32 = 40.7;
/// The "‹ Settings" line over a sub-page's title, its gap included.
pub const CRUMB_H: f32 = 37.5;
pub const CRUMB_SIZE: i32 = 26;

/// A row, the 6.5 px between two rows included (the focus pill is inset by half of it).
pub const ROW_TALL: f32 = 108.0;
pub const ROW_PLAIN: f32 = 76.0;
pub const ROW_PAD: f32 = 28.1;
pub const ROW_RAD: f32 = 13.0;
/// The title's baseline to the description's cap top.
pub const ROW_SUB_GAP: f32 = 19.0;
/// The value's column, and the switch in it.
pub const VALUE_W: f32 = 307.2;
pub const VALUE_GAP: f32 = 21.6;
pub const SWITCH: (f32, f32) = (69.1, 38.9);
pub const KNOB: f32 = 30.2;
pub const HEADER_H: f32 = 45.0;
pub const HEADER_LINE: f32 = 30.0;
pub const HEADER_TRACK: f32 = 3.33;
pub const DIVIDER_H: f32 = 44.0;
/// The divider's place over the next section's header.
pub const DIVIDER_DY: f32 = -27.0;
/// How far the focused row stays from the list's edges while it scrolls.
pub const SCROLL_MARGIN: f32 = 86.4;

pub const ROW_FILL: [f32; 4] = [0.914, 0.910, 0.933, 1.0];
pub const ROW_INK: [f32; 4] = [0.133, 0.133, 0.133, 1.0];
pub const ROW_SUB_INK: [f32; 4] = [0.267, 0.267, 0.267, 1.0];
pub const COPY_INK: [f32; 4] = [1.0, 1.0, 1.0, 0.85];
pub const SUB: [f32; 4] = [1.0, 1.0, 1.0, 0.8];
/// The focused key of the PIN pad.
pub const KEY_FILL: [f32; 4] = [0.945, 0.925, 0.914, 1.0];
pub const KEY_IDLE: [f32; 4] = [1.0, 1.0, 1.0, 0.12];
pub const ERROR_INK: [f32; 4] = [1.0, 0.816, 0.816, 1.0];
pub const KEY_INK: [f32; 4] = [0.067, 0.067, 0.067, 1.0];
pub const AMBER: [f32; 4] = [0.898, 0.627, 0.051, 1.0];

/// The title size for `title`: the column is 461 px, which holds about 10 letters at the full size.
// ponytail: counts letters; measure the longest word if a language breaks one in the middle.
pub fn title_size(title: &str) -> i32 {
    if title.split_whitespace().any(|w| w.chars().count() > 10) { TITLE_SIZE_LONG } else { TITLE_SIZE }
}

/// Our own words, English and Spanish (`src/i18n-es.ts`), where Płyń's catalogs say something else.
pub mod words {
    fn es() -> bool { plx_os::i18n::current().language() == plx_os::i18n::Language::Es }
    macro_rules! words {
        ($($name:ident: $en:literal, $es:literal;)*) => {$(
            pub fn $name() -> &'static str { if es() { $es } else { $en } }
        )*};
    }
    words! {
        root_copy: "Settings apply to this Plex profile on this television. Appearance applies to every profile. You can return here from the profile menu at any time.",
            "La configuración se aplica a este perfil de Plex en este televisor. La apariencia se aplica a todos los perfiles. Puedes volver aquí desde el menú de perfil en cualquier momento.";
        home: "Home", "Inicio";
        home_screen: "Home screen", "Pantalla de Inicio";
        home_screen_sub: "Choose which libraries appear as tabs, shelves and in search.", "Elige qué bibliotecas aparecen como pestañas, filas y en la búsqueda.";
        on_home: "What appears on Home?", "¿Qué aparece en Inicio?";
        on_home_copy: "Choose which libraries appear on your Home screen, as tabs and as shelves, and in search.",
            "Elige qué bibliotecas aparecen en tu pantalla de Inicio, como pestañas y como filas, y en la búsqueda.";
        choose_libraries: "Choose your libraries", "Elige tus bibliotecas";
        choose_libraries_copy: "Pick the libraries you want on Home, as tabs and shelves, and in search. You can change this later in Settings \u{2192} Home screen.",
            "Elige las bibliotecas que quieres en Inicio, como pestañas y filas, y en la búsqueda. Puedes cambiarlo luego en Configuración \u{2192} Pantalla de Inicio.";
        appearance: "Appearance", "Apariencia";
        theme: "Theme", "Tema";
        theme_sub: "The colors behind Settings, the libraries, Watchlist and Search.", "Los colores detrás de Configuración, las bibliotecas, Mi lista y la búsqueda.";
        hero: "Hero rotation", "Rotación del carrusel";
        hero_sub: "How long each featured title stays on Home before moving to the next.", "Cuánto tiempo se muestra cada título destacado en Inicio antes de pasar al siguiente.";
        background: "Background", "Fondo";
        background_sub: "Behind Movies, TV Shows and Home's rows: the selected title's art, this blurred. Off shows the theme.",
            "Detrás de Películas, Series y las filas de Inicio: la imagen del título elegido, así de desenfocada. Desactivado muestra el tema.";
        editions: "Group editions", "Agrupar ediciones";
        editions_sub: "A movie with several editions (Director's Cut, Extended…) shows as one poster, and its page lets you pick the edition. Off lists each one.",
            "Una película con varias ediciones (Director's Cut, Extendida…) aparece como un solo póster, y en su página eliges la edición. Desactivado muestra cada una.";
        playback: "Playback", "Reproducción";
        autoplay: "Autoplay next episode", "Reproducir el siguiente episodio";
        autoplay_sub: "Start the next episode after a short countdown when an episode ends.", "Inicia el siguiente episodio tras una breve cuenta regresiva cuando termina uno.";
        skip_intros: "Skip intros automatically", "Saltar intros automáticamente";
        skip_intros_sub: "Jump past an episode's opening when the server has detected it.", "Salta la introducción de un episodio cuando el servidor la ha detectado.";
        spoilers: "Hide spoilers", "Ocultar spoilers";
        spoilers_sub: "Blur the pictures and summaries of episodes you haven't started.", "Difumina las imágenes y los resúmenes de los episodios que no has empezado.";
        audio: "Audio language", "Idioma del audio";
        audio_sub: "Start on this audio track when a title has it. Tracks you pick for a title are kept.",
            "Empieza con esta pista de audio cuando el título la tenga. Se respetan las pistas que elijas en cada título.";
        anime: "Anime audio language", "Idioma del audio del anime";
        anime_sub: "Used instead of Audio language for anime (a library or genre named Anime).", "Se usa en lugar de Idioma del audio para el anime (una biblioteca o un género llamado Anime).";
        subtitles: "Subtitle language", "Idioma de los subtítulos";
        subtitles_sub: "Start with these subtitles when a title has them. Tracks you pick for a title are kept.",
            "Empieza con estos subtítulos cuando el título los tenga. Se respetan las pistas que elijas en cada título.";
        on_top: "Languages shown first", "Idiomas que se muestran primero";
        on_top_sub: "At the top of the subtitle list. The rest wait under Other languages.", "Arriba en la lista de subtítulos. Los demás quedan en Otros idiomas.";
        audios_own: "The audio's", "El del audio";
        automatic: "Automatic", "Automático";
        same_as_audio: "Same as Audio language", "Igual que Idioma del audio";
        files_default: "File's default", "El predeterminado del archivo";
        subtitle_style: "Subtitle appearance", "Apariencia de subtítulos";
        subtitle_style_sub: "Size and background of subtitles, with a live example.", "Tamaño y fondo de los subtítulos, con una vista previa.";
        social: "Social", "Social";
        friends: "Friends' activity", "Actividad de amigos";
        friends_sub: "Each title's page shows who watched, rated or watchlisted it: you and your Plex friends.",
            "La página de cada título muestra quién lo vio, calificó o añadió a su lista: tú y tus amigos de Plex.";
        watchlist: "Watchlist", "Mi lista";
        watchlist_sub: "A Watchlist tab and Home row, and a button to add or remove titles on their page.",
            "Una pestaña y una fila en Inicio con Mi lista, y un botón para añadir o quitar títulos en su página.";
        profile: "Profile", "Perfil";
        remember: "Remember profile", "Recordar perfil";
        language: "Language", "Idioma";
        language_sub: "The app's language on this television. System follows the TV. It changes when the app starts again.",
            "El idioma de la app en este televisor. Sistema sigue al televisor. Cambia al abrir la app de nuevo.";
        lg: "LG TV", "Televisor LG";
        lg_playback: "LG playback", "Reproducción en LG";
        lg_playback_sub: "Quality, direct play, Dolby Vision, receiver sound, the player's look and more.",
            "Calidad, reproducción directa, Dolby Vision, sonido al receptor, el aspecto del reproductor y más.";
        lg_playback_copy: "Playback options for LG televisions, from the engine under PlxTizen. They apply to this profile.",
            "Opciones de reproducción para televisores LG, del motor que usa PlxTizen. Se aplican a este perfil.";
        system: "System", "Sistema";
        about: "About PlxTizen", "Acerca de PlxTizen";
        about_sub: "Version and project information.", "Versión e información del proyecto.";
        off: "Off", "Desactivado";
        no_blur: "No blur", "Sin desenfoque";
        light: "Light", "Suave";
        medium: "Medium", "Mediano";
        strong: "Strong", "Fuerte";
        language_copy: "The app's language on this television. System follows the TV. A change shows the next time PlxTizen opens: press Back on Home and choose Exit.",
            "El idioma de la app en este televisor. Sistema sigue al televisor. El cambio se ve la próxima vez que abras PlxTizen: pulsa Atrás en Inicio y elige Salir.";
        wrong_pin: "Incorrect PIN. Try again.", "PIN incorrecto. Inténtalo de nuevo.";
        sign_in: "Sign in to your Plex account", "Inicia sesión en tu cuenta de Plex";
        visit_link: "Visit this link in a browser", "Visita este enlace en un navegador";
        enter_code: "enter this code", "e ingresa este código";
        or: "OR", "O";
        scan_qr: "Use the camera on your mobile device to scan the QR code", "Usa la cámara de tu teléfono para escanear el código QR";
        about_copy: "An unofficial Plex client for LG webOS TVs. Built on Płyń, GPL-3.", "Un cliente no oficial de Plex para televisores LG webOS. Basado en Płyń, GPL-3.";
        source_title: "Source code", "Código fuente";
        source_sub: "Where the source of PlxTizen and of Płyń is.", "Dónde está el código de PlxTizen y de Płyń.";
        licence_note: "PlxTizen for LG is built on Płyń (Plyn), whose notice follows.", "PlxTizen para LG está basado en Płyń (Plyn), cuyo aviso sigue.";
        privacy_body: "PlxTizen sends no crash reports, no usage statistics and no reports of any other kind, and it does not look for updates.\n\nPLEX\n\nIt talks to plex.tv to sign you in, find your servers and profiles, read your Watchlist and Plex's catalog, and keep the audio and subtitle language of your account. Plex's own privacy policy applies there: https://www.plex.tv/about/privacy-legal/\n\nYOUR SERVERS\n\nIt talks to the Plex Media Servers you use, to browse and play your titles and to keep your place in them.\n\nTHE PLAYER'S LOOK\n\nSettings \u{2192} LG playback \u{2192} Player HUD can download other looks for the player. It contacts the site they come from only when you open its gallery or install one.\n\nON THIS TELEVISION\n\nIt keeps your Plex sign-in, the servers and profiles it knows, your settings, your recent searches, temporary pictures and a short technical log. Signing out removes the sign-in and what belongs to it.",
            "PlxTizen no envía informes de errores, ni estadísticas de uso, ni informes de ningún otro tipo, y no busca actualizaciones.\n\nPLEX\n\nSe comunica con plex.tv para iniciar tu sesión, encontrar tus servidores y perfiles, leer tu lista y el catálogo de Plex, y guardar el idioma de audio y subtítulos de tu cuenta. Ahí se aplica la política de privacidad de Plex: https://www.plex.tv/about/privacy-legal/\n\nTUS SERVIDORES\n\nSe comunica con los Plex Media Server que usas, para explorar y reproducir tus títulos y recordar por dónde vas.\n\nEL ASPECTO DEL REPRODUCTOR\n\nConfiguración \u{2192} Reproducción en LG \u{2192} HUD del reproductor puede descargar otros aspectos para el reproductor. Solo contacta con el sitio de donde vienen cuando abres su galería o instalas uno.\n\nEN ESTE TELEVISOR\n\nGuarda tu inicio de sesión de Plex, los servidores y perfiles que conoce, tus ajustes, tus búsquedas recientes, imágenes temporales y un breve registro técnico. Al cerrar sesión se borra el inicio de sesión y lo que depende de él.";
        privacy_sub: "What PlxTizen keeps on this television and who it talks to.", "Qué guarda PlxTizen en este televisor y con quién se comunica.";
        code_note: "The code refreshes on its own every 15 minutes.", "El código se renueva solo cada 15 minutos.";
    }

    pub fn about_body(version: &str, build: &str) -> String {
        if es() {
            format!("Versión {version}\nCompilación {build}\n\nPlxTizen para LG\ngithub.com/kvalle22/plx-webos\n\nBasado en Płyń (Plyn), de Gleb Linnik\n\u{a9} 2026 Gleb Linnik\ngithub.com/plyn-tv/plyn\n\nCódigo abierto con licencia GPL-3.0-or-later, sin garantía.\n\nPlxTizen es una aplicación independiente y no oficial. Plex, Inc., LG Electronics Inc. y los autores de Płyń no la producen, ni la respaldan, ni están afiliados a ella.")
        } else {
            format!("Version {version}\nBuild {build}\n\nPlxTizen for LG\ngithub.com/kvalle22/plx-webos\n\nBuilt on Płyń (Plyn) by Gleb Linnik\n\u{a9} 2026 Gleb Linnik\ngithub.com/plyn-tv/plyn\n\nOpen source under GPL-3.0-or-later, without warranty.\n\nPlxTizen is an independent, unofficial application. It is not produced by, endorsed by, or affiliated with Plex, Inc., LG Electronics Inc. or the authors of Płyń.")
        }
    }
    pub fn source_body(build: &str) -> String {
        if es() {
            format!("PlxTizen para LG, compilación {build}:\n\nhttps://github.com/kvalle22/plx-webos\n\nPłyń (Plyn), la aplicación en la que se basa:\n\nhttps://github.com/plyn-tv/plyn\n\nAmbas tienen licencia GPL-3.0-or-later: puedes modificarlas y redistribuirlas con las mismas condiciones.")
        } else {
            format!("PlxTizen for LG, build {build}:\n\nhttps://github.com/kvalle22/plx-webos\n\nPłyń (Plyn), the app it is built on:\n\nhttps://github.com/plyn-tv/plyn\n\nBoth are licensed under GPL-3.0-or-later: you may modify and redistribute them under the same terms.")
        }
    }

    pub fn if_missing(language: &str) -> String {
        if es() { format!("Si no hay {language}") } else { format!("If {language} isn't available") }
    }
    pub fn if_missing_sub(language: &str) -> String {
        if es() { format!("Se usa cuando un título no tiene ninguna pista en {language}.") } else { format!("Used when a title has no {language} track.") }
    }
    pub fn then(first: &str, second: &str) -> String {
        if es() { format!("{first}, luego {second}") } else { format!("{first}, then {second}") }
    }
    pub fn remember_sub(name: &str) -> String {
        if es() { format!("Abrir {name} al iniciar en lugar de preguntar quién está viendo.") } else { format!("Open {name} on launch instead of asking who's watching.") }
    }
    pub fn libraries(n: i64) -> String {
        match (es(), n == 1) {
            (true, true) => format!("{n} biblioteca"),
            (true, false) => format!("{n} bibliotecas"),
            (false, true) => format!("{n} library"),
            (false, false) => format!("{n} libraries"),
        }
    }
    pub fn every(seconds: u8) -> String {
        if seconds == 0 { off().to_owned() } else if es() { format!("Cada {seconds} s") } else { format!("Every {seconds} s") }
    }
    pub fn blur(b: Option<u8>) -> &'static str {
        match b { None => off(), Some(0) => no_blur(), Some(10) => light(), Some(25) => medium(), Some(_) => strong() }
    }
    pub fn theme_name(id: &str) -> &'static str {
        let (en, spanish) = match id {
            "amber" => ("Amber dusk", "Atardecer ámbar"),
            "slate" => ("Slate violet", "Violeta pizarra"),
            "midnight" => ("Midnight blue", "Azul medianoche"),
            "ocean" => ("Ocean", "Océano"),
            "teal" => ("Deep teal", "Verde azulado"),
            "forest" => ("Forest night", "Bosque nocturno"),
            "aubergine" => ("Aubergine", "Berenjena"),
            "crimson" => ("Crimson night", "Carmesí nocturno"),
            "indigo" => ("Electric indigo", "Índigo eléctrico"),
            _ => ("Graphite", "Grafito"),
        };
        if es() { spanish } else { en }
    }
}
