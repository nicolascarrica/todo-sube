//! Plays what `sound.rs` composes.

use macroquad::audio::{
    load_sound_from_bytes, play_sound, play_sound_once, stop_sound, PlaySoundParams, Sound,
};

use crate::sound::{wav, Cue, BASS, MELODY};

const EFFECT_VOLUME: f32 = 0.25;
const MUSIC_VOLUME: f32 = 0.08;

pub struct Speaker {
    effects: Vec<(Cue, Sound)>,
    music: Sound,
    muted: bool,
}

impl Speaker {
    /// Prepares every sound and starts the music.
    pub async fn new() -> Self {
        let mut effects = Vec::new();
        for cue in Cue::ALL {
            effects.push((cue, load(&wav(&[cue.notes()], EFFECT_VOLUME)).await));
        }
        let music = load(&wav(&[&MELODY, &BASS], MUSIC_VOLUME)).await;
        let speaker = Speaker {
            effects,
            music,
            muted: false,
        };
        speaker.start_music();
        speaker
    }

    pub fn play(&self, cue: Cue) {
        if self.muted {
            return;
        }
        if let Some((_, sound)) = self.effects.iter().find(|(kind, _)| *kind == cue) {
            play_sound_once(sound);
        }
    }

    /// Turns all sound off, or back on.
    pub fn toggle(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            stop_sound(&self.music);
        } else {
            self.start_music();
        }
    }

    fn start_music(&self) {
        let params = PlaySoundParams {
            looped: true,
            volume: 1.0,
        };
        play_sound(&self.music, params);
    }
}

async fn load(file: &[u8]) -> Sound {
    load_sound_from_bytes(file)
        .await
        .expect("the game builds its own WAV files")
}
