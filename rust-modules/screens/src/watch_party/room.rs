use plx_appkit::watch_party::{Here, PartyView, Status};
use plx_os::i18n::msg;
use plx_ui::follow_copy::PictureSlot;
use plx_ui::form::{Form, FormSection, RowKind};
use plx_ui::icons::Icon;
use plx_ui::label::{HAlign, Label, VAlign};
use plx_ui::table::{draw_caps_label, Row, BOARD_CAPS_TRACK_PX};
use plx_ui::{theme, Painter, Rect};

use super::super::family::SettingsPage;
use super::{Act, RowId};
use plx_ui::plx_look::social::{words as ours, TOGETHER};

pub(crate) use plx_appkit::watch_party::{makes_host, person_label, status_text};

pub(crate) fn delta_text(delta_ms: i64) -> String {
    let delta = plx_ui::fmt::clock(delta_ms.abs());
    if delta_ms < 0 {
        msg::watch_party_here_shorter(&delta)
    } else {
        msg::watch_party_here_longer(&delta)
    }
}

/// PlxTizen fork: where our room stands, in a line.
pub(crate) fn ours_status(view: &PartyView) -> String {
    match view.here {
        Here::Away if view.lobby => ours::starting().to_owned(),
        _ if view.lobby => ours::lobby().to_owned(),
        Here::NoMedia => ours::waiting(view.host_name().unwrap_or(ours::the_host())),
        Here::Looking => ours::looking().to_owned(),
        Here::NoCopy => ours::not_here().to_owned(),
        Here::Watching | Here::Away | Here::Mismatch { .. } => msg::watch_party_here_watching().to_owned(),
    }
}

/// Our room: the title, who is here and how far each has loaded it, and the way out.
fn ours_form(view: &PartyView) -> Form<RowId, Act, SettingsPage> {
    let title = Row::new(media_line(view).unwrap_or_default()).detail(ours_status(view));
    let title = match view.here {
        Here::Away => FormSection::new("").item(RowId::Watch, RowKind::Button, Act::Watch, title.licon(Icon::Play)),
        Here::NoCopy => FormSection::new("").item(RowId::SearchAgain, RowKind::Button, Act::SearchAgain, title.licon(Icon::Search)),
        _ => FormSection::new("").item(RowId::Media, RowKind::Button, Act::Leave, title).inert(true),
    };
    let mut people = FormSection::new(msg::watch_party_people_section(view.people.len() as i64));
    for (index, person) in view.people.iter().enumerate() {
        let word = match person.status {
            Some(Status::Playing) => ours::ready(),
            Some(Status::NotWatching) => ours::failed(),
            Some(Status::Choosing | Status::Joining) => ours::loading(),
            None if person.host => ours::keeps_time(),
            None => "",
        };
        let row = Row::new(person_label(person));
        let row = if word.is_empty() { row } else { row.value(word) };
        people = people.item(RowId::Person(index.min(u8::MAX as usize) as u8), RowKind::Button, Act::MakeHost(0), row).inert(true);
    }
    let mut ways = FormSection::new("");
    if view.lobby && view.here != Here::Away { ways = ways.item(RowId::Start, RowKind::Button, Act::Start, Row::new(ours::start()).licon(Icon::Play)) }
    let form = Form::new().section(title).section(people).section(ways.item(RowId::Leave, RowKind::Button, Act::Leave, Row::new(ours::leave())));
    if !view.lobby { return form }
    let mut friends = FormSection::new(ours::invite_section());
    match view.friends.as_deref() {
        None => friends = friends.note(ours::loading()),
        Some([]) => friends = friends.note(ours::no_friends()),
        Some(all) => for (index, f) in all.iter().take(super::MOST).enumerate() {
            let row = Row::new(f.name.clone()).detail(if f.home { ours::home_profile() } else { ours::friend() })
                .value(if f.invited { ours::invited() } else { ours::invite() });
            friends = friends.item(RowId::Friend(index as u8), RowKind::Button, Act::Invite(index as u8), row);
        }
    }
    form.section(friends)
}

pub(crate) fn here_text(view: &PartyView) -> String {
    match view.here {
        Here::NoMedia if view.host => msg::watch_party_here_nothing_host().to_owned(),
        Here::NoMedia => msg::watch_party_here_nothing_guest().to_owned(),
        Here::Looking => msg::watch_party_here_looking().to_owned(),
        Here::Watching => msg::watch_party_here_watching().to_owned(),
        Here::Away => msg::watch_party_here_ready().to_owned(),
        Here::Mismatch { delta_ms } => delta_text(delta_ms),
        Here::NoCopy => msg::watch_party_here_no_copy().to_owned(),
    }
}

pub(crate) fn media_line(view: &PartyView) -> Option<String> {
    let media = view.media.as_ref()?;
    Some(match &media.episode {
        Some(episode) => format!("{} · {}", episode.show, media.title),
        None => media.title.clone(),
    })
}

pub(crate) fn card_line(view: &PartyView, room_time: &str) -> String {
    let year = view.media.as_ref().filter(|media| media.episode.is_none()).and_then(|media| media.year).map(|year| year.to_string());
    let last = match view.here {
        Here::Away | Here::Mismatch { .. } => Some(room_time.to_owned()).filter(|time| !time.is_empty()),
        Here::NoCopy => Some(msg::watch_party_search_again().to_owned()),
        Here::NoMedia | Here::Looking | Here::Watching => None,
    };
    [year, Some(here_text(view)), last].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

fn card(view: &PartyView) -> Option<(RowId, Act, Icon)> {
    match view.here {
        Here::Away => Some((RowId::Watch, Act::Watch, Icon::Play)),
        Here::Mismatch { .. } => Some((RowId::Mismatch, Act::Mismatch, Icon::Play)),
        Here::NoCopy => Some((RowId::SearchAgain, Act::SearchAgain, Icon::Search)),
        Here::NoMedia | Here::Looking | Here::Watching => None,
    }
}

pub(crate) fn opening_row(view: &PartyView) -> RowId {
    match view.here {
        Here::Away => RowId::Watch,
        _ if view.lobby => RowId::Start,
        Here::Mismatch { .. } => RowId::Mismatch,
        Here::NoCopy => RowId::SearchAgain,
        Here::NoMedia | Here::Looking | Here::Watching if view.host => RowId::Control,
        Here::NoMedia | Here::Looking | Here::Watching => RowId::Leave,
    }
}

pub(crate) fn survivor(id: RowId, view: &PartyView) -> Option<RowId> {
    if room_form(view, "").contains(&id) {
        return Some(id);
    }
    match id {
        RowId::Person(index) if !view.people.is_empty() => {
            let last = u8::try_from(view.people.len() - 1).unwrap_or(u8::MAX);
            Some(RowId::Person(index.min(last)))
        }
        _ => None,
    }
}

pub(crate) fn room_form(view: &PartyView, room_time: &str) -> Form<RowId, Act, SettingsPage> {
    if TOGETHER { return ours_form(view) }
    let playing = FormSection::new(msg::watch_party_now_playing_section());
    let detail = card_line(view, room_time);
    let playing = match (media_line(view), card(view)) {
        (Some(title), Some((id, act, icon))) => playing.item(id, RowKind::Button, act, Row::new(title).server_label().detail(detail).licon(icon)),
        (None, Some((id, act, icon))) => playing.item(id, RowKind::Button, act, Row::new(here_text(view)).licon(icon)),
        (Some(title), None) => playing.item(RowId::Media, RowKind::Button, Act::Leave, Row::new(title).server_label().detail(detail)).inert(true),
        (None, None) => playing.note(here_text(view)),
    };
    let mut people = FormSection::new(msg::watch_party_people_section(view.people.len() as i64));
    for (index, person) in view.people.iter().enumerate() {
        let mut row = Row::new(person_label(person));
        if person.host {
            row = row.licon(Icon::Star);
        }
        if let Some(status) = person.status {
            row = row.value(status_text(status));
        }
        let index = index.min(u8::MAX as usize) as u8;
        people = people.item(RowId::Person(index), RowKind::Button, Act::MakeHost(index), row).inert(person.status == Some(Status::Joining));
    }
    let last = if view.host {
        FormSection::new(msg::watch_party_room_section())
            .item(RowId::Control, RowKind::Toggle, Act::Control, Row::new(msg::watch_party_everyone_controls()).toggle(view.everyone_controls))
            .item(RowId::Lock, RowKind::Toggle, Act::Lock, Row::new(msg::watch_party_lock()).toggle(view.locked))
            .separator()
            .item(RowId::Leave, RowKind::Button, Act::Leave, Row::new(msg::watch_party_leave()))
            .item(RowId::End, RowKind::Button, Act::End, Row::new(msg::watch_party_end()).licon(Icon::Close).danger())
    } else {
        people = people.separator().item(RowId::Leave, RowKind::Button, Act::Leave, Row::new(msg::watch_party_leave()));
        let form = Form::new().section(playing).section(people);
        return form;
    };
    Form::new().section(playing).section(people).section(last)
}

pub(crate) struct CodeBlock {
    pub(crate) code: String,
    pub(crate) facts: Vec<super::facts::Fact>,
}

pub(crate) const CODE_SIZE: i32 = theme::size::DISPLAY;

impl CodeBlock {
    pub(crate) fn of(view: &PartyView) -> CodeBlock {
        CodeBlock { code: view.code.clone(), facts: super::facts::in_room(view) }
    }

    pub(crate) fn facts_top(slot_y: f32) -> f32 {
        let (cap_top, baseline) = plx_gfx::text::text_cap_band(CODE_SIZE, 1);
        Self::code_top(slot_y) + (baseline - cap_top) + theme::space::MD
    }

    fn code_top(slot_y: f32) -> f32 {
        slot_y + plx_ui::table::caps_band_h() + theme::space::SM
    }

    pub(crate) fn rules_at(&self, slot_y: f32) -> Vec<f32> {
        super::facts::rules(self.facts.len(), Self::facts_top(slot_y), true)
    }
}

impl PictureSlot for CodeBlock {
    fn draw(&self, p: Painter, slot: Rect, measure: &dyn plx_machine::machine::Measure) {
        let caps = plx_ui::table::caps_band(slot.x, slot.y, slot.w);
        draw_caps_label(p, caps, msg::watch_party_code_section(), slot.w, theme::TEXT_TERTIARY, BOARD_CAPS_TRACK_PX, measure);
        if let Ok(code) = std::ffi::CString::new(self.code.as_str()) {
            Label::new(code.as_ptr(), CODE_SIZE, theme::TEXT_HEADING)
                .bold()
                .h(HAlign::Left)
                .v(VAlign::CapTop)
                .draw(p, Rect::new(slot.x, Self::code_top(slot.y), slot.w, CODE_SIZE as f32));
        }
        super::facts::draw(p, &self.facts, slot.x, Self::facts_top(slot.y), slot.w, &self.rules_at(slot.y), measure);
    }
}
