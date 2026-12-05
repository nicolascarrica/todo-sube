//! Sound effects and music, written as notes and turned into WAV data in code,
//! so there are no sound files and no licenses to track.
//! Pure logic: playing them happens in `speaker.rs`.

use crate::game::State;
use crate::street::Deal;

/// A short sound that tells the player something happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// A dialog or a menu moved.
    Blip,
    /// Money came in.
    Coin,
    /// Money went out, the hard way.
    Bad,
    /// The phone rings.
    Ring,
    /// Somebody stops the player.
    Alert,
    /// The house is bought.
    Fanfare,
}

/// A pitch in hertz and how long it lasts in seconds. A pitch of zero is a rest.
pub type Note = (f32, f32);

const REST: f32 = 0.0;
const C3: f32 = 130.81;
const D3: f32 = 146.83;
const F3: f32 = 174.61;
const G3: f32 = 196.00;
const A3: f32 = 220.00;
const C5: f32 = 523.25;
const D5: f32 = 587.33;
const E5: f32 = 659.25;
const F5: f32 = 698.46;
const G5: f32 = 783.99;
const A5: f32 = 880.00;
const B5: f32 = 987.77;
const C6: f32 = 1046.50;
const E6: f32 = 1318.51;

impl Cue {
    pub const ALL: [Cue; 6] = [
        Cue::Blip,
        Cue::Coin,
        Cue::Bad,
        Cue::Ring,
        Cue::Alert,
        Cue::Fanfare,
    ];

    pub fn notes(self) -> &'static [Note] {
        match self {
            Cue::Blip => &[(A5, 0.04)],
            Cue::Coin => &[(B5, 0.07), (E6, 0.18)],
            Cue::Bad => &[(A3, 0.12), (F3, 0.12), (C3, 0.25)],
            Cue::Ring => &[
                (C6, 0.06),
                (G5, 0.06),
                (C6, 0.06),
                (G5, 0.06),
                (REST, 0.12),
                (C6, 0.06),
                (G5, 0.06),
                (C6, 0.06),
                (G5, 0.06),
            ],
            Cue::Alert => &[(E5, 0.08), (REST, 0.04), (E5, 0.16)],
            Cue::Fanfare => &[(C5, 0.12), (E5, 0.12), (G5, 0.12), (C6, 0.45)],
        }
    }
}

/// The length of one beat of the music.
const BEAT: f32 = 0.2;

/// The tune that loops while playing: four bars of eight beats.
#[rustfmt::skip]
pub const MELODY: [Note; 32] = [
    (E5, BEAT), (G5, BEAT), (A5, BEAT), (G5, BEAT),
    (E5, BEAT), (REST, BEAT), (C5, BEAT), (D5, BEAT),
    (F5, BEAT), (A5, BEAT), (C6, BEAT), (A5, BEAT),
    (F5, BEAT), (REST, BEAT), (E5, BEAT), (F5, BEAT),
    (G5, BEAT), (B5, BEAT), (G5, BEAT), (D5, BEAT),
    (G5, BEAT), (REST, BEAT), (A5, BEAT), (B5, BEAT),
    (C6, BEAT), (G5, BEAT), (E5, BEAT), (G5, BEAT),
    (C5, BEAT), (REST, BEAT), (REST, BEAT), (D5, BEAT),
];

/// The bass under the melody, one note every two beats.
#[rustfmt::skip]
pub const BASS: [Note; 16] = [
    (C3, 2.0 * BEAT), (G3, 2.0 * BEAT), (C3, 2.0 * BEAT), (G3, 2.0 * BEAT),
    (F3, 2.0 * BEAT), (C3, 2.0 * BEAT), (F3, 2.0 * BEAT), (C3, 2.0 * BEAT),
    (G3, 2.0 * BEAT), (D3, 2.0 * BEAT), (G3, 2.0 * BEAT), (D3, 2.0 * BEAT),
    (C3, 2.0 * BEAT), (G3, 2.0 * BEAT), (C3, 2.0 * BEAT), (G3, 2.0 * BEAT),
];

/// The sound to play when the game goes from one state to another, if any.
pub fn cue(before: &State, after: &State) -> Option<Cue> {
    if before == after {
        return None;
    }
    Some(match after {
        State::Payment { .. } => Cue::Coin,
        State::BetResult { prize: 0 } | State::Caught { .. } => Cue::Bad,
        State::BetResult { .. } => Cue::Coin,
        State::StreetDeal(Deal::Profit(_) | Deal::Stamped(_)) => Cue::Coin,
        State::StreetDeal(Deal::Scammed(_) | Deal::Robbed(_)) => Cue::Bad,
        // Only the first time: later changes are the player moving the cursor.
        State::Ringing { .. } if !matches!(before, State::Ringing { .. }) => Cue::Ring,
        State::Accosted { .. } if !matches!(before, State::Accosted { .. }) => Cue::Alert,
        State::Finale(_) => Cue::Fanfare,
        State::Intro { .. }
        | State::Walking
        | State::Reading { .. }
        | State::NewDay { .. }
        | State::Exchanging { .. }
        | State::Hustling(_)
        | State::Shopping { .. }
        | State::Betting(_)
        | State::HouseOffer { .. }
        | State::Summary { .. }
        | State::Accosted { .. }
        | State::StreetDeal(_)
        | State::Ringing { .. }
        | State::PhoneScreen
        | State::App { .. }
        | State::PhoneShop { .. }
        | State::Fighting(_) => Cue::Blip,
    })
}

/// Samples per second, the rate the audio library works at.
const SAMPLE_RATE: u32 = 44_100;
/// How long each note takes to fade in and out, so that it does not click.
const FADE_SECONDS: f32 = 0.005;

/// Builds a WAV file that plays all the `voices` at once, as square waves like
/// the ones of old handheld consoles. `volume` goes from 0.0 to 1.0.
pub fn wav(voices: &[&[Note]], volume: f32) -> Vec<u8> {
    let mut samples: Vec<f32> = Vec::new();
    for voice in voices {
        let mut at = 0;
        for &(pitch, seconds) in *voice {
            let length = (seconds * SAMPLE_RATE as f32) as usize;
            if samples.len() < at + length {
                samples.resize(at + length, 0.0);
            }
            if pitch > REST {
                for index in 0..length {
                    let time = index as f32 / SAMPLE_RATE as f32;
                    let wave = if (time * pitch).fract() < 0.5 {
                        1.0
                    } else {
                        -1.0
                    };
                    let fade = (time.min(seconds - time) / FADE_SECONDS).clamp(0.0, 1.0);
                    samples[at + index] += wave * fade * volume / voices.len() as f32;
                }
            }
            at += length;
        }
    }
    encode(&samples)
}

/// Writes the header of a mono 16-bit WAV file followed by the samples.
fn encode(samples: &[f32]) -> Vec<u8> {
    let data_bytes = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(44 + data_bytes as usize);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes()); // Size of the format block.
    file.extend_from_slice(&1u16.to_le_bytes()); // Plain samples, not compressed.
    file.extend_from_slice(&1u16.to_le_bytes()); // One channel.
    file.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    file.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // Bytes per second.
    file.extend_from_slice(&2u16.to_le_bytes()); // Bytes per sample.
    file.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample.
    file.extend_from_slice(b"data");
    file.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        file.extend_from_slice(&value.to_le_bytes());
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staying_in_the_same_state_is_silent() {
        assert_eq!(cue(&State::Walking, &State::Walking), None);
    }

    #[test]
    fn the_phone_rings_once_and_then_only_blips() {
        let ringing = |accept| State::Ringing {
            place: crate::tile::Place::Bank,
            accept,
        };
        assert_eq!(cue(&State::Walking, &ringing(false)), Some(Cue::Ring));
        assert_eq!(cue(&ringing(false), &ringing(true)), Some(Cue::Blip));
    }

    #[test]
    fn a_wav_file_has_a_header_and_two_bytes_per_sample() {
        let file = wav(&[&[(440.0, 0.5)]], 0.5);
        assert_eq!(&file[0..4], b"RIFF");
        assert_eq!(file.len(), 44 + 22_050 * 2);
    }

    #[test]
    fn melody_and_bass_last_the_same() {
        let length = |notes: &[Note]| notes.iter().map(|note| note.1).sum::<f32>();
        assert!((length(&MELODY) - length(&BASS)).abs() < 0.001);
    }

    #[test]
    fn every_cue_makes_some_noise() {
        for cue in Cue::ALL {
            assert!(cue.notes().iter().any(|note| note.0 > REST));
        }
    }
}
