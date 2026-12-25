//! PlxTizen fork: the app's own sounds (plx-tizen `src/ui/sound.ts`): a tick on every press, a chime when someone joins or leaves a Watch
//! together room. Made here, not read from files. While the menus are up ([`awake`]) the
//! device stays open, silent: the television swallows the start of the first sound after it opens. In the player it opens for a chime only and
//! closes after a quiet while, so that nothing of ours holds the sound output while a film plays.

use std::os::raw::{c_int, c_void};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use crate::audio::{BYTES_PER_FRAME, CHANNELS, SAMPLE_RATE};
use crate::sys::{self, SDL_AudioSpec, AUDIO_S16LSB, SDL_INIT_AUDIO};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound { Click, Join, Leave }

/// About 11 ms: a tick has to follow the key at once.
const CALLBACK_SAMPLES: u16 = 512;
const QUIET: Duration = Duration::from_secs(5);
/// Silence before a chime on a device that has just opened (a click cannot wait).
const LEAD: isize = SAMPLE_RATE as isize / 5;

/// (pitch, start, length, loudness) of each note, in seconds: struck, then fading.
fn notes(sound: Sound) -> &'static [(f32, f32, f32, f32)] {
    match sound {
        Sound::Click => &[(1880.0, 0.0, 0.006, 0.4)],
        Sound::Join => &[(587.3, 0.0, 0.26, 0.14), (880.0, 0.07, 0.36, 0.14)],
        Sound::Leave => &[(392.0, 0.0, 0.2, 0.24), (261.6, 0.13, 0.3, 0.24)],
    }
}

/// The sound as mono samples.
fn made(sound: Sound) -> Vec<i16> {
    let notes = notes(sound);
    let rate = SAMPLE_RATE as f32;
    let end = notes.iter().map(|n| n.1 + n.2).fold(0.0, f32::max);
    (0..(end * rate) as usize).map(|i| {
        let at = i as f32 / rate;
        let sum: f32 = notes.iter().filter(|n| at >= n.1 && at < n.1 + n.2).map(|&(pitch, start, length, loud)| {
            let t = at - start;
            let fade = (1.0 - t / length).powi(2) * (t / 0.002).min(1.0);
            (t * pitch * std::f32::consts::TAU).sin() * fade * loud
        }).sum();
        (sum.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16
    }).collect()
}

type Voices = Mutex<Vec<(Arc<[i16]>, isize)>>;

/// What is sounding, mixed into `dst` (stereo S16LE); what has ended is dropped.
fn mix(voices: &mut Vec<(Arc<[i16]>, isize)>, dst: &mut [u8]) {
    for frame in dst.chunks_exact_mut(BYTES_PER_FRAME) {
        let sum: i32 = voices.iter_mut().filter_map(|(pcm, at)| { *at += 1; usize::try_from(*at - 1).ok().and_then(|i| pcm.get(i)).map(|s| i32::from(*s)) }).sum();
        let sample = (sum.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16).to_le_bytes();
        frame[..2].copy_from_slice(&sample);
        frame[2..].copy_from_slice(&sample);
    }
    voices.retain(|(pcm, at)| *at < pcm.len() as isize);
}

unsafe extern "C" fn callback(voices: *mut c_void, stream: *mut u8, len: c_int) {
    if stream.is_null() || len <= 0 { return }
    let dst = std::slice::from_raw_parts_mut(stream, len as usize);
    dst.fill(0);
    // SAFETY: `open` hands over a `&'static Voices`
    if let Some(voices) = (voices as *const Voices).as_ref() { mix(&mut voices.lock().unwrap_or_else(|e| e.into_inner()), dst) }
}

fn open(voices: &'static Voices) -> u32 {
    let spec = |callback, userdata| SDL_AudioSpec { freq: SAMPLE_RATE as c_int, format: AUDIO_S16LSB, channels: CHANNELS as u8, silence: 0,
        samples: CALLBACK_SAMPLES, padding: 0, size: 0, callback, userdata };
    let desired = spec(Some(callback), voices as *const Voices as *mut c_void);
    let mut obtained = spec(None, std::ptr::null_mut());
    unsafe {
        let dev = sys::SDL_OpenAudioDevice(std::ptr::null(), 0, &desired, &mut obtained, 0);
        if dev != 0 { sys::SDL_PauseAudioDevice(dev, 0) }
        dev
    }
}

/// SDL's audio, up the standard way: on LG's SDL a driver brought up by name (`SDL_AudioInit`) opens no device (55UR7300PSA, 2026-12-25).
fn bring_up() -> bool {
    unsafe { !sys::SDL_GetCurrentAudioDriver().is_null() || sys::SDL_InitSubSystem(SDL_INIT_AUDIO) == 0 }
}

fn why() -> String {
    // SAFETY: SDL answers a string of this thread, never null
    unsafe { std::ffi::CStr::from_ptr(sys::SDL_GetError()) }.to_string_lossy().into_owned()
}

enum Ask { Play(Sound), Awake(bool) }

fn run(line: Receiver<Ask>) {
    // It comes up once, here, and stays: the theme music then finds it up and leaves it up (`audio::SubsystemTeardown::Preexisting`).
    let up = bring_up();
    plx_base::eventlog::log(&format!("ui-sounds: driver {}", if up { "up".to_owned() } else { why() }));
    if !up { return }
    let made = [Sound::Click, Sound::Join, Sound::Leave].map(|s| Arc::<[i16]>::from(made(s)));
    let voices: &'static Voices = Box::leak(Box::default());
    let (mut dev, mut held, mut retried, mut told) = (0, false, false, false);
    loop {
        let ask = if dev == 0 || held { line.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { line.recv_timeout(QUIET) };
        let sound = match ask {
            Ok(Ask::Play(sound)) => Some(sound),
            Ok(Ask::Awake(on)) => { held = on; if !on { continue } None }
            Err(ended) => {
                if dev != 0 { unsafe { sys::SDL_CloseAudioDevice(std::mem::take(&mut dev)) } }
                if ended == RecvTimeoutError::Disconnected { return }
                continue
            }
        };
        let fresh = dev == 0;
        if fresh {
            dev = open(voices);
            if dev == 0 && !std::mem::replace(&mut retried, true) {
                // someone else brought the driver up in a way that opens nothing: once more from the start
                plx_base::eventlog::log(&format!("ui-sounds: no device ({}), the driver again", why()));
                unsafe { sys::SDL_AudioQuit() };
                if bring_up() { dev = open(voices) }
            }
            if !std::mem::replace(&mut told, true) {
                plx_base::eventlog::log(&if dev == 0 { format!("ui-sounds: no device: {}", why()) } else { "ui-sounds: open".to_owned() });
            }
        }
        if let (Some(sound), true) = (sound, dev != 0) {
            let at = if fresh && sound != Sound::Click { -LEAD } else { 0 };
            voices.lock().unwrap_or_else(|e| e.into_inner()).push((Arc::clone(&made[sound as usize]), at));
        }
    }
}

static LINE: OnceLock<Sender<Ask>> = OnceLock::new();

/// Once, at launch, where SDL plays sound. Before it, and where it is never called, [`play`] does nothing.
pub fn start() {
    let (line, sounds) = std::sync::mpsc::channel();
    if plx_base::task::spawn("ui-sounds", move || run(sounds)).is_some() { let _ = LINE.set(line); }
}

pub fn play(sound: Sound) {
    if let Some(line) = LINE.get() { let _ = line.send(Ask::Play(sound)); }
}

/// Said every frame, passed on when it changes: the menus are up, so the next click must be heard whole.
pub fn awake(on: bool) {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let Some(line) = LINE.get() else { return };
    if SAID.swap(on, std::sync::atomic::Ordering::Relaxed) != on { let _ = line.send(Ask::Awake(on)); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_are_heard_and_end() {
        for sound in [Sound::Click, Sound::Join, Sound::Leave] {
            let pcm = made(sound);
            let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!((3_000..20_000).contains(&peak), "{sound:?} peaks at {peak}");
            assert!(pcm.last().unwrap().abs() < 300, "{sound:?} fades out");
        }
        assert!(made(Sound::Click).len() < SAMPLE_RATE / 100);
    }

    #[test]
    fn two_at_once_are_added_and_dropped_when_done() {
        let mut voices: Vec<(Arc<[i16]>, isize)> = vec![(Arc::from([100, 200, 300]), 0), (Arc::from([i16::MAX]), 0)];
        let mut out = [0u8; 2 * BYTES_PER_FRAME];
        mix(&mut voices, &mut out);
        let samples: Vec<i16> = out.chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert_eq!((samples.as_slice(), voices.len()), ([i16::MAX, i16::MAX, 200, 200].as_slice(), 1));
        mix(&mut voices, &mut out);
        assert!(voices.is_empty());
        voices.push((Arc::from([500]), -1));
        mix(&mut voices, &mut out);
        assert_eq!((i16::from_le_bytes([out[0], out[1]]), i16::from_le_bytes([out[4], out[5]])), (0, 500), "a lead of silence");
    }
}
