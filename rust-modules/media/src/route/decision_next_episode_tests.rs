//! The Next episode persistence seam: durable-first, one `feature.used` per durable pick. The pick is
//! the seated profile's own (P1a), so each test signs a profile in.
use super::prefs_characterisation_tests::{picked, sign_in};
use super::*;
use plx_telemetry::diag::schema::{DiagEvent, Feature};
use plx_plex::plex::session::{NextEpisodeMode, NextEpisodeModePref};

struct Restore(NextEpisodeMode);
impl Drop for Restore {
    fn drop(&mut self) {
        restore_next_episode_mode(self.0);
    }
}

/// **A durable pick is live, read back by the next load, and reported once** (as the mode alone).
#[test]
fn a_durable_pick_is_live_persisted_and_reported_once() {
    let _g = plx_base::testlock::serial();
    let session = plx_plex::plex::session::TempSession::new("next-episode-set");
    sign_in(&session);
    let _restore = Restore(next_episode_mode());
    restore_next_episode_mode(NextEpisodeMode::Countdown);

    let (saved, events) = plx_telemetry::diag::test_events::capture(|| set_next_episode_mode(NextEpisodeMode::AfterCredits));
    assert!(saved);
    assert_eq!(next_episode_mode(), NextEpisodeMode::AfterCredits);
    assert_eq!(picked::<NextEpisodeModePref>(), Some(NextEpisodeMode::AfterCredits));
    assert_eq!(
        events,
        [DiagEvent::FeatureUsed { feature: Feature::NextEpisode(NextEpisodeMode::AfterCredits) }]
    );

    // choosing the default again is the profile's own value, and still a (reported) pick
    let (saved, events) = plx_telemetry::diag::test_events::capture(|| set_next_episode_mode(NextEpisodeMode::Countdown));
    assert!(saved);
    assert_eq!(picked::<NextEpisodeModePref>(), Some(NextEpisodeMode::Countdown));
    assert_eq!(events.len(), 1);
}

/// **A failed write claims nothing**: the live value stays and nothing is reported.
#[test]
fn a_failed_write_changes_and_reports_nothing() {
    let _g = plx_base::testlock::serial();
    let session = plx_plex::plex::session::TempSession::new("next-episode-failed");
    sign_in(&session);
    let _restore = Restore(next_episode_mode());
    restore_next_episode_mode(NextEpisodeMode::Countdown);
    // the session file's parent is a regular file, so no write can land
    let dir = std::env::temp_dir().join(format!("plxnative-next-episode-blocked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("blocker"), b"x").unwrap();
    plx_plex::plex::session::redirect_for_test(Some(dir.join("blocker").join("auth.json")));

    let (saved, events) = plx_telemetry::diag::test_events::capture(|| set_next_episode_mode(NextEpisodeMode::Off));
    plx_plex::plex::session::redirect_for_test(None);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!saved);
    assert_eq!(next_episode_mode(), NextEpisodeMode::Countdown);
    assert!(events.is_empty(), "{events:?}");
}

/// The Up Next still is a card, and a card's placement history is keyed by the ADDRESS of its
/// thumb path (`plx_ui::widgets::Art::motion_identity_for`). The screen reads the per-frame
/// [`PlaybackSession::publication`], so a publication that copies the path hands the card a new
/// identity every frame: its placement stays unknown, a still that is not in the cache yet is
/// declined for ever, and each decline asks for another frame — a player screen that never comes
/// to rest (the `site-up-next` screenshot scene timed out on exactly this).
#[test]
fn every_publication_lends_the_same_up_next_thumb() {
    let mut ps = PlaybackSession::IDLE;
    ps.up_next = Some(UpNext { thumb: "/library/metadata/2011003/thumb/1".into(), ..Default::default() }.into());
    let (a, b) = (ps.publication(), ps.publication());
    let (a, b) = (up_next(&a).unwrap(), up_next(&b).unwrap());
    assert_eq!(a.thumb, "/library/metadata/2011003/thumb/1");
    assert_eq!(a.thumb.as_ptr(), b.thumb.as_ptr(), "two frames must see one card identity");
}

/// PlxTizen fork: a speed is chosen for a show (plx-tizen `player.ts` `speedFor`): its next episode keeps it, another
/// title starts at 1x.
#[test]
fn the_speed_stays_for_the_same_show_only() {
    let mut ps = PlaybackSession::IDLE;
    ps.cur_rk = "11".into();
    ps.cur_show_rk = "10".into();
    ps.requested_rate_permille = 1500;
    let next = |rk: &str, show: &str| PlaybackRequest {
        sid: ps.cur_sid, rk: rk.into(), part: String::new(), vcodec: String::new(), acodec: String::new(), title: String::new(),
        ctx: String::new(), preview: false, live: None, version: None, show_rk: show.into(), adopted_play_queue: None,
    };
    assert_eq!(ps.rate_for(&next("12", "10")), 1500, "the next episode");
    assert_eq!(ps.rate_for(&next("21", "20")), 1000, "another show");
    assert_eq!(ps.rate_for(&next("30", "")), 1000, "a movie");
    assert_eq!(ps.rate_for(&next("11", "")), 1500, "the same title again");
    assert_eq!(ps.rate_for(&next("", "")), 1000, "a channel names no title");
}
