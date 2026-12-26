//! PlxTizen fork: **a lower quality on offer** (plx-tizen `src/ui/player.ts` `noteStall`, `answerOffer`). The video stopped to load twice in
//! two minutes at a quality the viewer fixed: the connection may not carry it. It is only offered; "Auto" lowers itself.
use std::sync::Mutex;

use plx_media::player::{self, PlaybackState};
use plx_media::route::{self, PlaybackSession, Quality};
use plx_ui::plx_look::player::offer as pill;

const STALLS: usize = 2;
const WINDOW_MS: u32 = 120_000;
/// Loading this soon after a start or a seek isn't a stall.
const GRACE_MS: u32 = 6_000;
const SHOWN_MS: u32 = 20_000;
/// After "no", not again before this.
const AGAIN_MS: u32 = 300_000;

struct Offer {
    playback: u32,
    started: bool,
    loading: bool,
    calm_from: u32,
    again_from: u32,
    stalls: Vec<u32>,
    offered: Option<(Quality, u32)>,
}

static OFFER: Mutex<Offer> = Mutex::new(Offer { playback: 0, started: false, loading: false, calm_from: 0, again_from: 0, stalls: Vec::new(), offered: None });

fn offer() -> std::sync::MutexGuard<'static, Offer> { OFFER.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }
fn reached(now: u32, at: u32) -> bool { now.wrapping_sub(at) < u32::MAX / 2 }

/// The next quality down: from Original, the first well below the file's own rate.
fn lower(ladder: &[Quality], now: Quality, file_kbps: i64) -> Option<Quality> {
    let rate = |q: &Quality| q.ceiling().map_or(0, |c| i64::from(c.max_kbps));
    let below = &ladder[ladder.iter().position(|q| *q == now)? + 1..];
    let fixed = || below.iter().filter(|q| rate(q) > 0);
    let fits = fixed().find(|q| now == Quality::Original && file_kbps > 0 && rate(q) * 4 < file_kbps * 3);
    fits.or_else(|| fixed().next()).copied()
}

impl Offer {
    /// One look at the player. Answers whether this stall is the one that asks.
    fn see(&mut self, now: u32, playback: u32, state: PlaybackState, refilling: bool) -> bool {
        if self.playback != playback {
            (self.playback, self.started, self.loading, self.offered) = (playback, false, false, None);
            self.stalls.clear();
        }
        let loading = refilling || (state == PlaybackState::Buffering && self.started);
        match state {
            _ if loading => {}
            PlaybackState::Playing => if !std::mem::replace(&mut self.started, true) { self.calm_from = now.wrapping_add(GRACE_MS) },
            PlaybackState::Resolving | PlaybackState::Connecting | PlaybackState::Seeking => self.calm_from = now.wrapping_add(GRACE_MS),
            _ => {}
        }
        let was = std::mem::replace(&mut self.loading, loading);
        let begins = loading && !was;
        if self.offered.is_some_and(|(_, until)| reached(now, until)) { self.offered = None }
        if !begins || !self.started || self.offered.is_some() || !reached(now, self.calm_from) || (self.again_from != 0 && !reached(now, self.again_from)) { return false }
        self.stalls.retain(|at| now.wrapping_sub(*at) < WINDOW_MS);
        self.stalls.push(now);
        if self.stalls.len() < STALLS { return false }
        self.stalls.clear();
        true
    }
}

/// A frame of the player. Answers whether the pill has to be drawn again.
pub(super) fn step(ps: &PlaybackSession, now: u32) -> bool {
    let mut offer = offer();
    let state = player::state(ps);
    let refilling = player::rebuffering(ps) == Some(true);
    let asks = offer.see(now, route::playback_trace_generation(), state, refilling);
    if asks && !player::audio_switching() && !route::is_live(ps) && !route::forced_direct_play(ps) && ps.quality_pick_carriable() {
        let quality = route::quality();
        if let Some(next) = lower(route::available_quality_ladder(), quality, route::transport_kbps(ps)).filter(|_| quality != Quality::Auto) {
            plx_base::eventlog::log(&format!("offer: stopped to load {STALLS} times at {quality:?}: {next:?}"));
            offer.offered = Some((next, now.wrapping_add(SHOWN_MS)));
        }
    }
    if matches!(state, PlaybackState::Idle | PlaybackState::Error) { offer.offered = None }
    pill::set(offer.offered.map(|(q, _)| q.label()))
}

/// OK takes the offer (the quality to go on with); Back is "not now".
pub(super) fn answer(take: bool, now: u32) -> Option<Quality> {
    let mut offer = offer();
    let (quality, _) = offer.offered.take()?;
    pill::set(None);
    if !take { offer.again_from = now.wrapping_add(AGAIN_MS).max(1) }
    take.then_some(quality)
}

#[cfg(test)]
mod tests {
    use super::*;
    use PlaybackState::{Buffering, Playing, Seeking};

    fn fresh() -> Offer { Offer { playback: 0, started: false, loading: false, calm_from: 0, again_from: 0, stalls: Vec::new(), offered: None } }

    #[test]
    fn the_second_stall_in_two_minutes_asks() {
        let mut o = fresh();
        assert!(!o.see(1_000, 1, Buffering, false), "the start's own loading");
        assert!(!o.see(2_000, 1, Playing, false));
        assert!(!o.see(4_000, 1, Buffering, false), "too soon after the start");
        assert!(!o.see(5_000, 1, Playing, false));
        assert!(!o.see(20_000, 1, Buffering, false), "the first");
        assert!(!o.see(20_100, 1, Buffering, false), "the same one");
        assert!(!o.see(22_000, 1, Playing, false));
        assert!(o.see(60_000, 1, Playing, true), "the second, told by the player itself");
    }

    #[test]
    fn a_seek_an_old_stall_and_a_no_do_not_count() {
        let mut o = fresh();
        o.see(1_000, 1, Playing, false);
        assert!(!o.see(20_000, 1, Buffering, false));
        o.see(21_000, 1, Playing, false);
        o.see(30_000, 1, Seeking, false);
        assert!(!o.see(32_000, 1, Buffering, false), "loading after a seek");
        o.see(33_000, 1, Playing, false);
        assert!(!o.see(200_000, 1, Buffering, false), "the first is long gone");
        o.see(201_000, 1, Playing, false);
        o.again_from = 500_000;
        assert!(!o.see(210_000, 1, Buffering, false), "said no");
        o.see(211_000, 1, Playing, false);
        assert!(!o.see(510_000, 1, Buffering, false));
        o.see(511_000, 1, Playing, false);
        assert!(o.see(520_000, 1, Buffering, false));
    }

    #[test]
    fn from_original_it_goes_below_the_files_own_rate() {
        use Quality::{Auto, Original, P1080, P1080High, P480, P720, P720Low};
        let ladder = [Auto, Original, P1080High, P1080, P720, P720Low, P480];
        assert_eq!(lower(&ladder, Original, 60_000), Some(P1080High));
        assert_eq!(lower(&ladder, Original, 6_000), Some(P720));
        assert_eq!(lower(&ladder, Original, 0), Some(P1080High), "a rate nobody knows");
        assert_eq!(lower(&ladder, P720, 6_000), Some(P720Low));
        assert_eq!(lower(&ladder, P480, 6_000), None);
    }
}
