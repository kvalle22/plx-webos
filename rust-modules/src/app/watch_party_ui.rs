#![deny(clippy::wildcard_enum_match_arm)]

use super::bridge::Bridge;
use plx_appkit::watch_party::WatchPartyReq;
use plx_owp::message::Control;
use plx_owp::party::Request;

pub(crate) const NOTICE_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Relay {
    Local(String),
    Public,
    Refused,
}

pub(crate) fn relay_for(developer_build: bool, trigger: Option<&str>, notice_accepted: bool) -> Relay {
    if let Some(base) = trigger.filter(|base| !base.is_empty()) {
        return Relay::Local(base.to_owned());
    }
    if developer_build || !notice_accepted {
        return Relay::Refused;
    }
    Relay::Public
}

pub(crate) fn party_name(raw: &str) -> Option<String> {
    let folded = super::watch_party_media::descriptor_text(raw)?;
    let cut: String = folded.chars().take(plx_owp::text::MAX_NAME_LENGTH).collect();
    let cut = cut.trim_end();
    (!cut.is_empty()).then(|| cut.to_owned())
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    Open(Request),
    Room(Request),
    Notice,
}

pub(crate) fn step_of(request: WatchPartyReq) -> Step {
    match request {
        WatchPartyReq::Create => Step::Open(Request::Create),
        WatchPartyReq::Join { code } => Step::Open(Request::Join { code, create: false }),
        WatchPartyReq::Leave => Step::Room(Request::Leave),
        WatchPartyReq::End => Step::Room(Request::End),
        WatchPartyReq::EveryoneControls(everyone) => {
            Step::Room(Request::SetControl { mode: if everyone { Control::Everyone } else { Control::Host } })
        }
        WatchPartyReq::Lock(locked) => Step::Room(Request::Lock { locked }),
        WatchPartyReq::MakeHost { peer } => Step::Room(Request::TransferHost { peer_id: peer }),
        WatchPartyReq::AcceptMismatch => Step::Room(Request::AcceptMismatch),
        WatchPartyReq::DeclineMismatch => Step::Room(Request::DeclineMismatch),
        WatchPartyReq::SearchAgain => Step::Room(Request::ResolveAgain),
        WatchPartyReq::AcceptNotice | WatchPartyReq::Host { .. } | WatchPartyReq::Start | WatchPartyReq::Invite { .. } | WatchPartyReq::Social(_) => Step::Notice,
        WatchPartyReq::Rejoin { code } => {
            Step::Open(Request::Join { code: plx_owp::code::normalize(&code).unwrap_or(code), create: true })
        }
    }
}

#[cfg(feature = "devtriggers")]
fn relay_trigger() -> Option<String> {
    plx_base::devtrig::read("owprelay")
}

#[cfg(not(feature = "devtriggers"))]
fn relay_trigger() -> Option<String> {
    None
}

impl Bridge<'_> {
    pub(crate) fn execute_watch_party_request(&mut self, request: WatchPartyReq, now: u32) {
        if plx_ui::plx_look::social::TOGETHER { return self.execute_ours(request, now) }
        let asked = request.asked();
        let request = match step_of(request) {
            Step::Room(request) => return self.watch_party.ask(now, asked, request),
            Step::Notice => return self.accept_watch_party_notice(),
            Step::Open(request) => request,
        };
        let name = self.seated_profile_title().and_then(party_name);
        let Some(name) = name else { return self.watch_party.refuse(asked, "no_name") };
        match relay_for(cfg!(feature = "devtriggers"), relay_trigger().as_deref(), self.watch_party_notice_accepted()) {
            Relay::Local(base) => self.watch_party.open(now, &name, Some(&base), asked, request),
            Relay::Public => self.watch_party.open(now, &name, None, asked, request),
            Relay::Refused => self.watch_party.refuse(asked, "no_relay"),
        }
    }
}

impl Bridge<'_> {
    /// PlxTizen fork: what our pages ask of the room ([`super::plx_together`]).
    fn execute_ours(&mut self, request: WatchPartyReq, now: u32) {
        match request {
            WatchPartyReq::Join { code } => {
                let me = self.seated_in_room();
                self.watch_party.join_ours(now, &code, me, false);
            }
            WatchPartyReq::Rejoin { code } => {
                let me = self.seated_in_room();
                self.watch_party.join_ours(now, &code, me, true);
            }
            WatchPartyReq::Host { sid, rk, resume_ms } => {
                let me = self.seated_in_room();
                let Some(machine) = plx_plex::plex::client_for(sid).map(|c| c.machine_id().to_owned()) else { return };
                self.watch_party.host_ours(now, &machine, &rk, resume_ms, me);
            }
            WatchPartyReq::Start => self.watch_party.start_ours(),
            WatchPartyReq::Invite { uid } => {
                let me = self.seated_in_room();
                self.watch_party.invite_ours(&uid, &me);
            }
            WatchPartyReq::Social(req) => {
                let who = self.social_asker();
                self.watch_party.social.ask(req, who);
            }
            WatchPartyReq::Leave | WatchPartyReq::End => self.watch_party.leave_ours(),
            WatchPartyReq::SearchAgain => self.watch_party.search_ours(),
            WatchPartyReq::Create | WatchPartyReq::EveryoneControls(_) | WatchPartyReq::Lock(_) | WatchPartyReq::MakeHost { .. }
            | WatchPartyReq::AcceptMismatch | WatchPartyReq::DeclineMismatch | WatchPartyReq::AcceptNotice => {}
        }
    }
}

pub(crate) fn watch_with_room(
    pages: &mut plx_ui::dispatch::Dispatcher<super::bridge::AppHost>,
    bridge: &mut Bridge<'_>,
    resources: &mut super::content::CommandResources<'_>,
    now: u32,
) {
    let Some(launch) = bridge.watch_party_launch(now) else {
        plx_base::eventlog::log("watchparty: watch refused: no copy is chosen");
        return;
    };
    let Some(sid) = plx_plex::plex::id_of_machine(&launch.machine) else {
        plx_base::eventlog::log("watchparty: watch refused: the chosen copy's server is not in this profile");
        return;
    };
    super::bridge::dismiss_surfaces(pages);
    let replacing = super::bridge::player(pages).is_some();
    if replacing {
        super::playback::exit_player(resources.player, &mut resources.adapters.player, resources.repause_at, resources.refresh_hubs, pages);
    }
    bridge.metadata_run(plx_data::stores::metadata::MetadataCmd::RequestDetail { sid, rk: launch.rating_key.clone() });
    // PlxTizen fork: in our rooms the version this profile chose for the title, if it did
    let chosen = plx_media::route::chosen_version(plx_media::route::item_sid(sid), &launch.rating_key).filter(|_| plx_ui::plx_look::social::TOGETHER);
    let version = Some(chosen.unwrap_or(plx_plex::plex::MediaId(launch.version)));
    let wait = super::input::MenuPlayAwait::for_external_launch(sid, launch.rating_key, false, launch.resume_ns, None, true, now)
        .with_version(version);
    *resources.menu_play_await = Some(if replacing { wait.outlasting_player() } else { wait });
    plx_base::eventlog::log(&format!(
        "watchparty: watch opens the chosen copy{}{}",
        if replacing { " in place of the playing one" } else { "" },
        if launch.resume_ns.is_some() { " at the room position" } else { "" }
    ));
}

pub(crate) fn pump(app: &mut super::App, now: u32) {
    let in_player = super::bridge::player(&app.pages).is_some();
    let room_shown = app.runtime.bridge(&mut app.bridge).bar_room(&app.pages);
    let following = app.runtime.bridge(&mut app.bridge).watch_party_pump(now, &mut app.player.session, &mut app.adapters.player, in_player);
    if app.runtime.bridge(&mut app.bridge).bar_room(&app.pages) != room_shown {
        app.note_presentation_damage(plx_machine::present::Provenance::Lifecycle);
    }
    follow_room(app, following, now);
    cover(app);
}

/// PlxTizen fork: the lobby stands over our player for as long as it only holds the room's title; a title that failed says so itself.
fn cover(app: &mut super::App) {
    let (parked, guest) = app.runtime.bridge(&mut app.bridge).party_parked();
    // The host's lobby has its own buttons: its page goes back on top of the player, and the cover only stands until it is there.
    let ours = parked && app.runtime.bridge(&mut app.bridge).party_shown().lobby;
    let covered = guest || (ours && !super::bridge::lobby_over_player(&mut app.pages));
    plx_playback_contract::feed::HELD.store(parked, std::sync::atomic::Ordering::Relaxed);
    if plx_ui::plx_look::social::cover::set(covered) || covered { app.note_presentation_damage(plx_machine::present::Provenance::Lifecycle) }
}

/// Under the cover no page takes a key. Back, and a guest's OK (its one button), leave the room, and the player with it.
pub(super) fn cover_inputs(app: &mut super::App, now: u32) {
    use plx_machine::machine::{Edge, InputKind, Key};
    if !plx_ui::plx_look::social::cover::on() { return }
    let ours = app.runtime.bridge(&mut app.bridge).party_shown().lobby;
    let leaves = app.inputs.iter().any(|e| matches!(e.kind, InputKind::Key { key, edge: Edge::Down, .. } if key == Key::Back || (key == Key::Ok && !ours)));
    app.inputs.retain(|e| matches!(e.kind, InputKind::Key { edge: Edge::Up, .. }));
    if !leaves { return }
    app.runtime.bridge(&mut app.bridge).watch_party_leave(now); // the player goes with it: `FollowEffect::Exit`
}

fn follow_room(app: &mut super::App, following: Vec<super::watch_party_follow::FollowEffect>, now: u32) {
    for effect in following {
        let super::App {
            runtime, bridge, pages, player, adapters, menu_play_await, repause_at, refresh_hubs, ptr, rec, boot_initial,
            theme_music, extension, pending_extension_play, ..
        } = &mut *app;
        match effect {
            super::watch_party_follow::FollowEffect::Show => super::bridge::dismiss_surfaces(pages),
            super::watch_party_follow::FollowEffect::Open => {
                let mut resources = super::content::CommandResources {
                    player,
                    adapters,
                    menu_play_await,
                    playback: &mut super::playback::LivePlaybackResources,
                    repause_at,
                    refresh_hubs,
                    ptr,
                    rec,
                    boot_initial,
                    theme_music,
                };
                watch_with_room(pages, &mut runtime.bridge(bridge), &mut resources, now);
            }
            super::watch_party_follow::FollowEffect::Go { prev, pick } => {
                // a play from here is admitted as one from a press is
                let _gate = super::run::ExtensionGateGuard::enter(&mut **extension, pending_extension_play);
                super::playback::go_for_the_room(&mut player.session, &mut adapters.player, prev, pick, pages, &mut runtime.bridge(bridge));
            }
            super::watch_party_follow::FollowEffect::Exit => {
                plx_base::eventlog::log("watchparty: the room cleared its media; the player on its copy closes");
                super::input::retire_menu_play_await(menu_play_await);
                if super::bridge::player(pages).is_some() { super::playback::exit_player(player, &mut adapters.player, repause_at, refresh_hubs, pages) }
            }
        }
    }
}

#[cfg(test)]
#[path = "watch_party_ui_tests.rs"]
mod tests;
