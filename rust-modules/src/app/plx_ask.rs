//! PlxTizen fork: the application's side of [`plx_ui::plx_look::ask`]: the keyboard, the keys, and the answer. Its one asker is the
//! subtitle search, in the player and on a title's page.
use plx_machine::machine::{Edge, Fx, InputKind, Key, MachineId, TextEdit};
use plx_ui::plx_look::ask;

/// Before the pages get their keys: while the box is up they are its own.
pub(super) fn inputs(app: &mut super::App) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static RAISED: AtomicBool = AtomicBool::new(false);
    if !ask::on() { return }
    if !RAISED.swap(true, Ordering::Relaxed) { crate::textinput::start(app.platform.shell) }
    let mut answer = None;
    app.inputs.retain(|e| {
        match &e.kind {
            // the press that opened the box ends in the page that took it
            InputKind::Key { edge: Edge::Up, .. } => return true,
            InputKind::Text(edit) => ask::edit(edit),
            InputKind::Key { key, sym, .. } => match (*key, *sym) {
                (_, plx_ui::consts::SDLK_BACKSPACE) => ask::edit(&TextEdit::Backspace),
                (_, plx_ui::consts::SDLK_CLEAR) => ask::edit(&TextEdit::Clear),
                (Key::Left, _) => ask::edit(&TextEdit::Left),
                (Key::Right, _) => ask::edit(&TextEdit::Right),
                (Key::Ok, _) => answer = Some(true),
                (Key::Back, _) => answer = Some(false),
                _ => {}
            },
            InputKind::SystemKeyboard(false) => answer = Some(false),
            _ => {}
        }
        false
    });
    app.note_presentation_damage(plx_machine::present::Provenance::Input);
    let Some(take) = answer else { return };
    RAISED.store(false, Ordering::Relaxed);
    crate::textinput::stop(app.platform.shell);
    if let Some(words) = ask::close().filter(|_| take) {
        app.pages.emit(MachineId::Nav, Fx::App(plx_screens::registry::AppFx::Store(plx_data::stores::StoreId::SubtitleSearch,
            plx_data::stores::StoreCmd::SubtitleSearch(plx_data::subsearch::SubSearchCmd::SetWords(words)))));
    }
}
