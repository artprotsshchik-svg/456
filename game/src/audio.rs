//! Процедурное аудио на Bevy Audio (`src/game/audio.ts` L1–320 + расширенный синтез с ADSR и шумом).
//! Все звуковые эффекты синтезируются в память в формате PCM-16 mono 44.1 кГц WAV при старте,
//! с мягким огибающим ADSR (без щелчков), многоголосием, фильтрованным шумом и UI-откликом.

use std::f64::consts::TAU;
use std::sync::Arc;

use bevy::audio::{AudioPlayer, AudioSink, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;
use roymed_core::engine::{SimAbilitySound, SimSound};

pub const AUDIO_SAMPLE_RATE: u32 = 44_100;
const MASTER_SYNTH_GAIN: f64 = 3.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundChannel {
    Master,
    Sfx,
    Ability,
    Music,
    Ui,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OscShape {
    Sine,
    Triangle,
    Sawtooth,
    Square,
    Noise,
}

#[derive(Debug, Clone, Copy)]
pub struct SynthNoteSpec {
    pub shape: OscShape,
    pub start_sec: f64,
    pub stop_sec: f64,
    pub freq_start: f64,
    pub freq_end: f64,
    pub freq_ramp_sec: f64,
    pub gain_start: f64,
    pub gain_end: f64,
    pub gain_ramp_sec: f64,
    /// Плавная атака в секундах (убирает жёсткие щелчки).
    pub attack_sec: f64,
}

impl SynthNoteSpec {
    #[inline]
    fn simple(
        shape: OscShape,
        start_sec: f64,
        stop_sec: f64,
        freq_start: f64,
        freq_end: f64,
        gain_start: f64,
    ) -> Self {
        let dur = (stop_sec - start_sec).max(0.01);
        Self {
            shape,
            start_sec,
            stop_sec,
            freq_start,
            freq_end,
            freq_ramp_sec: dur * 0.85,
            gain_start,
            gain_end: 0.001,
            gain_ramp_sec: dur,
            attack_sec: (dur * 0.08).clamp(0.003, 0.014),
        }
    }

    fn osc_sample(shape: OscShape, phase: f64) -> f64 {
        let cycle = (phase / TAU).rem_euclid(1.0);
        match shape {
            OscShape::Sine => phase.sin(),
            OscShape::Triangle => {
                let shifted = (cycle + 0.25).rem_euclid(1.0);
                1.0 - 4.0 * (shifted - 0.5).abs()
            }
            OscShape::Sawtooth => 2.0 * cycle - 1.0,
            OscShape::Square => {
                if cycle < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            OscShape::Noise => 0.0,
        }
    }
}

/// Синтезирует набор осцилляторов и фильтрованного шума с ADSR-огибающими в моно PCM-16 WAV буфер.
pub fn synth_notes_wav(notes: &[SynthNoteSpec], sample_rate: u32) -> Vec<u8> {
    let max_stop = notes
        .iter()
        .map(|n| n.stop_sec)
        .fold(0.0_f64, f64::max)
        .max(0.01);
    let total_samples = ((max_stop * sample_rate as f64).ceil() as usize).max(1);
    let mut mix = vec![0.0_f64; total_samples];
    let dt = 1.0 / sample_rate as f64;

    for (note_idx, note) in notes.iter().enumerate() {
        let start_idx = ((note.start_sec.max(0.0) * sample_rate as f64).floor() as usize)
            .min(total_samples);
        let stop_idx =
            ((note.stop_sec.max(note.start_sec) * sample_rate as f64).ceil() as usize)
                .min(total_samples);
        if stop_idx <= start_idx {
            continue;
        }

        let mut phase = 0.0_f64;
        let mut lcg: u64 = 0x9E37_79B9_7F4A_7C15
            ^ (note_idx as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mut lp_state = 0.0_f64;
        let dur = ((stop_idx - start_idx) as f64) * dt;
        let release_tail = (dur * 0.14).clamp(0.006, 0.025);

        for (offset, slot) in mix[start_idx..stop_idx].iter_mut().enumerate() {
            let local_t = offset as f64 * dt;

            let freq = if (note.freq_end - note.freq_start).abs() < f64::EPSILON
                || note.freq_ramp_sec <= 0.0
                || note.freq_start <= 0.0
                || note.freq_end <= 0.0
            {
                note.freq_start
            } else {
                let frac = (local_t / note.freq_ramp_sec).clamp(0.0, 1.0);
                note.freq_start * (note.freq_end / note.freq_start).powf(frac)
            };

            let mut gain = if note.gain_ramp_sec <= 0.0
                || note.gain_start <= 0.0
                || note.gain_end <= 0.0
            {
                note.gain_start
            } else {
                let frac = (local_t / note.gain_ramp_sec).clamp(0.0, 1.0);
                note.gain_start * (note.gain_end / note.gain_start).powf(frac)
            };

            if note.attack_sec > 0.0 && local_t < note.attack_sec {
                gain *= (local_t / note.attack_sec).clamp(0.0, 1.0);
            }
            let remain = dur - local_t;
            if remain < release_tail {
                gain *= (remain / release_tail).clamp(0.0, 1.0);
            }

            let wave = if note.shape == OscShape::Noise {
                lcg = lcg.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let raw = (((lcg >> 33) as f64) / (u32::MAX as f64)) * 2.0 - 1.0;
                // Однополюсный ФНЧ по freq (чем ниже freq, тем глуше шум)
                let alpha = ((TAU * freq.clamp(120.0, 14000.0) * dt) / (1.0 + TAU * freq.clamp(120.0, 14000.0) * dt)).clamp(0.02, 0.95);
                lp_state += alpha * (raw - lp_state);
                lp_state * 1.45
            } else {
                SynthNoteSpec::osc_sample(note.shape, phase)
            };

            *slot += wave * gain * MASTER_SYNTH_GAIN;
            phase = (phase + TAU * freq * dt).rem_euclid(TAU);
        }
    }

    // Мягкий tanh-лимитер предотвращает цифровой клиппинг в аккордах
    let pcm: Vec<i16> = mix
        .into_iter()
        .map(|s| ((s.tanh()).clamp(-0.98, 0.98) * i16::MAX as f64).round() as i16)
        .collect();
    encode_wav_mono_i16(&pcm, sample_rate)
}

/// Кодирует моно PCM-16 сэмплы в валидный RIFF/WAVE буфер.
pub fn encode_wav_mono_i16(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36_u32.saturating_add(data_bytes);
    let byte_rate = sample_rate * 2;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16_u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1_u16.to_le_bytes()); // PCM format = 1
    out.extend_from_slice(&1_u16.to_le_bytes()); // channels = 1
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2_u16.to_le_bytes()); // block align
    out.extend_from_slice(&16_u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

fn seq_notes(
    shape: OscShape,
    freqs: &[f64],
    stagger_sec: f64,
    gain_start: f64,
    ramp_sec: f64,
    stop_sec: f64,
) -> Vec<SynthNoteSpec> {
    freqs
        .iter()
        .enumerate()
        .map(|(i, &freq)| SynthNoteSpec {
            shape,
            start_sec: i as f64 * stagger_sec,
            stop_sec: i as f64 * stagger_sec + stop_sec,
            freq_start: freq,
            freq_end: freq,
            freq_ramp_sec: 0.0,
            gain_start,
            gain_end: 0.001,
            gain_ramp_sec: ramp_sec,
            attack_sec: 0.006,
        })
        .collect()
}

pub fn build_gather_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.095, 510.0, 810.0, 0.042),
            SynthNoteSpec::simple(OscShape::Triangle, 0.012, 0.085, 1020.0, 1460.0, 0.018),
            SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.045, 3200.0, 1800.0, 0.016),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_swing_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.13, 1950.0, 520.0, 0.046),
            SynthNoteSpec::simple(OscShape::Triangle, 0.005, 0.11, 290.0, 130.0, 0.044),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_token_pickup_wav() -> Vec<u8> {
    let mut notes = seq_notes(OscShape::Sine, &[659.25, 987.77, 1318.5], 0.036, 0.042, 0.12, 0.13);
    notes.push(SynthNoteSpec::simple(OscShape::Triangle, 0.036, 0.15, 1975.5, 1975.5, 0.016));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_sell_honey_wav() -> Vec<u8> {
    let mut notes = seq_notes(
        OscShape::Triangle,
        &[523.25, 659.25, 783.99, 1046.5],
        0.048,
        0.045,
        0.24,
        0.26,
    );
    notes.push(SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.30, 261.63, 261.63, 0.035));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_gate_open_wav() -> Vec<u8> {
    let mut notes = seq_notes(
        OscShape::Triangle,
        &[440.0, 554.37, 659.25, 880.0],
        0.06,
        0.052,
        0.30,
        0.34,
    );
    notes.push(SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.36, 220.0, 220.0, 0.038));
    notes.push(SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.14, 1400.0, 420.0, 0.030));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_ability_bomb_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.28, 175.0, 44.0, 0.075),
            SynthNoteSpec::simple(OscShape::Sawtooth, 0.0, 0.22, 130.0, 48.0, 0.045),
            SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.26, 2800.0, 320.0, 0.068),
            SynthNoteSpec::simple(OscShape::Noise, 0.04, 0.20, 6200.0, 1400.0, 0.028),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_ability_bolt_wav() -> Vec<u8> {
    let mut notes = seq_notes(
        OscShape::Triangle,
        &[660.0, 990.0, 1320.0, 1760.0],
        0.038,
        0.042,
        0.20,
        0.22,
    );
    notes.push(SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.16, 5400.0, 2200.0, 0.034));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_ability_buff_wav() -> Vec<u8> {
    let mut notes = seq_notes(
        OscShape::Sine,
        &[440.0, 554.37, 659.25, 880.0, 1108.73],
        0.04,
        0.042,
        0.24,
        0.26,
    );
    notes.push(SynthNoteSpec::simple(OscShape::Triangle, 0.0, 0.26, 220.0, 220.0, 0.025));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_convert_tick_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.095, 760.0, 1080.0, 0.036),
            SynthNoteSpec::simple(OscShape::Sine, 0.01, 0.085, 1140.0, 1520.0, 0.018),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_success_wav() -> Vec<u8> {
    let mut notes = seq_notes(
        OscShape::Triangle,
        &[523.25, 659.25, 783.99, 1046.5],
        0.055,
        0.048,
        0.28,
        0.32,
    );
    notes.push(SynthNoteSpec::simple(OscShape::Sine, 0.11, 0.38, 1567.98, 1567.98, 0.026));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_hit_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Triangle, 0.0, 0.10, 230.0, 72.0, 0.055),
            SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.065, 3400.0, 950.0, 0.042),
            SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.09, 115.0, 52.0, 0.045),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_hurt_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Sawtooth, 0.0, 0.19, 170.0, 62.0, 0.052),
            SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.12, 1600.0, 380.0, 0.040),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_sprinkler_place_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Triangle, 0.0, 0.07, 480.0, 620.0, 0.042),
            SynthNoteSpec::simple(OscShape::Sine, 0.04, 0.16, 880.0, 1174.0, 0.036),
            SynthNoteSpec::simple(OscShape::Noise, 0.045, 0.18, 4800.0, 2400.0, 0.022),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_quest_complete_wav() -> Vec<u8> {
    let mut notes = seq_notes(
        OscShape::Triangle,
        &[523.25, 659.25, 783.99, 1046.5, 1318.5],
        0.055,
        0.048,
        0.34,
        0.38,
    );
    notes.push(SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.42, 261.63, 261.63, 0.038));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_meteor_impact_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.24, 310.0, 58.0, 0.068),
            SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.22, 3200.0, 420.0, 0.055),
            SynthNoteSpec::simple(OscShape::Triangle, 0.04, 0.24, 680.0, 440.0, 0.024),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_memory_flip_wav(matched: bool) -> Vec<u8> {
    if matched {
        synth_notes_wav(
            &seq_notes(OscShape::Triangle, &[523.25, 659.25, 783.99], 0.045, 0.046, 0.16, 0.18),
            AUDIO_SAMPLE_RATE,
        )
    } else {
        synth_notes_wav(
            &[
                SynthNoteSpec::simple(OscShape::Triangle, 0.0, 0.12, 390.0, 260.0, 0.042),
                SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.04, 1800.0, 900.0, 0.015),
            ],
            AUDIO_SAMPLE_RATE,
        )
    }
}

pub fn build_ant_wave_wav() -> Vec<u8> {
    let mut notes = seq_notes(
        OscShape::Triangle,
        &[330.0, 440.0, 554.37],
        0.05,
        0.038,
        0.16,
        0.18,
    );
    notes.push(SynthNoteSpec::simple(OscShape::Square, 0.0, 0.14, 165.0, 165.0, 0.018));
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

pub fn build_ui_hover_wav() -> Vec<u8> {
    synth_notes_wav(
        &[SynthNoteSpec::simple(OscShape::Sine, 0.0, 0.038, 920.0, 1180.0, 0.018)],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_ui_click_wav() -> Vec<u8> {
    synth_notes_wav(
        &[
            SynthNoteSpec::simple(OscShape::Triangle, 0.0, 0.055, 620.0, 880.0, 0.028),
            SynthNoteSpec::simple(OscShape::Noise, 0.0, 0.02, 2600.0, 1200.0, 0.014),
        ],
        AUDIO_SAMPLE_RATE,
    )
}

pub fn build_ui_equip_wav() -> Vec<u8> {
    synth_notes_wav(
        &seq_notes(OscShape::Sine, &[587.33, 880.0, 1174.66], 0.035, 0.036, 0.12, 0.14),
        AUDIO_SAMPLE_RATE,
    )
}

/// Мягкий 8-секундный зацикленный солнечный эмбиент-пад для пасеки.
pub fn build_ambient_wav() -> Vec<u8> {
    let chords: [&[f64]; 4] = [
        &[261.63, 329.63, 392.00, 493.88],
        &[174.61, 220.00, 261.63, 329.63],
        &[196.00, 246.94, 293.66, 392.00],
        &[220.00, 261.63, 329.63, 392.00],
    ];
    let mut notes = Vec::with_capacity(16);
    for (idx, chord) in chords.iter().enumerate() {
        let start = idx as f64 * 2.0;
        let stop = start + 2.05;
        for &freq in *chord {
            notes.push(SynthNoteSpec {
                shape: OscShape::Sine,
                start_sec: start,
                stop_sec: stop,
                freq_start: freq,
                freq_end: freq,
                freq_ramp_sec: 0.0,
                gain_start: 0.011,
                gain_end: 0.008,
                gain_ramp_sec: 2.0,
                attack_sec: 0.25,
            });
        }
    }
    synth_notes_wav(&notes, AUDIO_SAMPLE_RATE)
}

/// Состояние звукового движка (каналы громкости, mute и детерминированный jitter для `gather`/`convert_tick`).
#[derive(Resource, Debug, Clone)]
pub struct SoundEngineState {
    muted: bool,
    master_volume: f32,
    sfx_volume: f32,
    ability_volume: f32,
    music_volume: f32,
    ui_volume: f32,
    rng_state: u32,
}

impl Default for SoundEngineState {
    fn default() -> Self {
        Self {
            muted: false,
            master_volume: 0.85,
            sfx_volume: 0.90,
            ability_volume: 0.85,
            music_volume: 0.35,
            ui_volume: 0.80,
            rng_state: 0x1357_2468,
        }
    }
}

impl SoundEngineState {
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn toggle_muted(&mut self) -> bool {
        self.muted = !self.muted;
        self.muted
    }

    pub fn channel_volume(&self, channel: SoundChannel) -> f32 {
        match channel {
            SoundChannel::Master => self.master_volume,
            SoundChannel::Sfx => self.sfx_volume,
            SoundChannel::Ability => self.ability_volume,
            SoundChannel::Music => self.music_volume,
            SoundChannel::Ui => self.ui_volume,
        }
    }

    pub fn set_channel_volume(&mut self, channel: SoundChannel, value: f32) {
        let clamped = if value <= 0.01 {
            0.0
        } else {
            value.clamp(0.0, 1.0)
        };
        match channel {
            SoundChannel::Master => self.master_volume = clamped,
            SoundChannel::Sfx => self.sfx_volume = clamped,
            SoundChannel::Ability => self.ability_volume = clamped,
            SoundChannel::Music => self.music_volume = clamped,
            SoundChannel::Ui => self.ui_volume = clamped,
        }
    }

    pub fn adjust_channel_volume(&mut self, channel: SoundChannel, delta: f32) -> f32 {
        let next = ((self.channel_volume(channel) + delta) * 20.0).round() / 20.0;
        self.set_channel_volume(channel, next);
        self.channel_volume(channel)
    }

    pub fn effective_volume(&self, channel: SoundChannel) -> f32 {
        if self.muted {
            return 0.0;
        }
        match channel {
            SoundChannel::Master => self.master_volume.clamp(0.0, 1.0),
            _ => (self.master_volume * self.channel_volume(channel)).clamp(0.0, 1.0),
        }
    }

    pub fn next_unit_f32(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = if x == 0 { 0x9E37_79B9 } else { x };
        (self.rng_state as f64 / u32::MAX as f64) as f32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiSoundKind {
    Hover,
    Click,
    Equip,
}

#[derive(Component)]
struct AmbientMusicMarker;

/// Предварительно синтезированный банк WAV-буферов в `Assets<AudioSource>`.
#[derive(Resource, Debug, Clone)]
pub struct SoundBank {
    pub gather: Handle<AudioSource>,
    pub swing: Handle<AudioSource>,
    pub token_pickup: Handle<AudioSource>,
    pub sell_honey: Handle<AudioSource>,
    pub gate_open: Handle<AudioSource>,
    pub ability_bomb: Handle<AudioSource>,
    pub ability_bolt: Handle<AudioSource>,
    pub ability_buff: Handle<AudioSource>,
    pub convert_tick: Handle<AudioSource>,
    pub success: Handle<AudioSource>,
    pub hit: Handle<AudioSource>,
    pub hurt: Handle<AudioSource>,
    pub sprinkler_place: Handle<AudioSource>,
    pub quest_complete: Handle<AudioSource>,
    pub meteor_impact: Handle<AudioSource>,
    pub memory_flip_match: Handle<AudioSource>,
    pub memory_flip_miss: Handle<AudioSource>,
    pub ant_wave: Handle<AudioSource>,
    pub ui_hover: Handle<AudioSource>,
    pub ui_click: Handle<AudioSource>,
    pub ui_equip: Handle<AudioSource>,
    pub ambient_music: Handle<AudioSource>,
}

fn add_wav_asset(assets: &mut Assets<AudioSource>, bytes: Vec<u8>) -> Handle<AudioSource> {
    assets.add(AudioSource {
        bytes: Arc::from(bytes.into_boxed_slice()),
    })
}

impl SoundBank {
    pub fn build(assets: &mut Assets<AudioSource>) -> Self {
        Self {
            gather: add_wav_asset(assets, build_gather_wav()),
            swing: add_wav_asset(assets, build_swing_wav()),
            token_pickup: add_wav_asset(assets, build_token_pickup_wav()),
            sell_honey: add_wav_asset(assets, build_sell_honey_wav()),
            gate_open: add_wav_asset(assets, build_gate_open_wav()),
            ability_bomb: add_wav_asset(assets, build_ability_bomb_wav()),
            ability_bolt: add_wav_asset(assets, build_ability_bolt_wav()),
            ability_buff: add_wav_asset(assets, build_ability_buff_wav()),
            convert_tick: add_wav_asset(assets, build_convert_tick_wav()),
            success: add_wav_asset(assets, build_success_wav()),
            hit: add_wav_asset(assets, build_hit_wav()),
            hurt: add_wav_asset(assets, build_hurt_wav()),
            sprinkler_place: add_wav_asset(assets, build_sprinkler_place_wav()),
            quest_complete: add_wav_asset(assets, build_quest_complete_wav()),
            meteor_impact: add_wav_asset(assets, build_meteor_impact_wav()),
            memory_flip_match: add_wav_asset(assets, build_memory_flip_wav(true)),
            memory_flip_miss: add_wav_asset(assets, build_memory_flip_wav(false)),
            ant_wave: add_wav_asset(assets, build_ant_wave_wav()),
            ui_hover: add_wav_asset(assets, build_ui_hover_wav()),
            ui_click: add_wav_asset(assets, build_ui_click_wav()),
            ui_equip: add_wav_asset(assets, build_ui_equip_wav()),
            ambient_music: add_wav_asset(assets, build_ambient_wav()),
        }
    }

    pub fn resolve_sim_sound(
        &self,
        sound: SimSound,
        state: &mut SoundEngineState,
    ) -> (Handle<AudioSource>, f32) {
        match sound {
            SimSound::Gather(pitch_scale) => {
                let jitter = 0.92 + state.next_unit_f32() * 0.16;
                let speed = (pitch_scale as f32 * jitter).clamp(0.4, 2.5);
                (self.gather.clone(), speed)
            }
            SimSound::Swing => (self.swing.clone(), 0.96 + state.next_unit_f32() * 0.08),
            SimSound::TokenPickup => (self.token_pickup.clone(), 1.0),
            SimSound::SellHoney => (self.sell_honey.clone(), 1.0),
            SimSound::GateOpen => (self.gate_open.clone(), 1.0),
            SimSound::Ability(SimAbilitySound::Bomb) => (self.ability_bomb.clone(), 1.0),
            SimSound::Ability(SimAbilitySound::Bolt) => (self.ability_bolt.clone(), 1.0),
            SimSound::Ability(SimAbilitySound::Buff) => (self.ability_buff.clone(), 1.0),
            SimSound::ConvertTick => {
                let speed = ((680.0 + state.next_unit_f32() * 240.0) / 800.0).clamp(0.5, 2.0);
                (self.convert_tick.clone(), speed)
            }
            SimSound::Success => (self.success.clone(), 1.0),
            SimSound::Hit => (self.hit.clone(), 0.94 + state.next_unit_f32() * 0.14),
            SimSound::Hurt => (self.hurt.clone(), 1.0),
            SimSound::SprinklerPlace => (self.sprinkler_place.clone(), 1.0),
            SimSound::QuestComplete => (self.quest_complete.clone(), 1.0),
            SimSound::MeteorImpact => (self.meteor_impact.clone(), 1.0),
            SimSound::AntWave => (self.ant_wave.clone(), 1.0),
        }
    }
}

/// Воспроизводит `SimSound` через Bevy `AudioPlayer` с учётом громкости канала.
pub fn play_sim_sound(
    commands: &mut Commands,
    bank: &SoundBank,
    state: &mut SoundEngineState,
    sound: SimSound,
) {
    let channel = match sound {
        SimSound::Ability(_) => SoundChannel::Ability,
        _ => SoundChannel::Sfx,
    };
    let vol = state.effective_volume(channel);
    if vol <= 0.001 {
        return;
    }
    let (handle, speed) = bank.resolve_sim_sound(sound, state);
    commands.spawn((
        AudioPlayer::new(handle),
        PlaybackSettings::DESPAWN
            .with_speed(speed)
            .with_volume(Volume::Linear(vol)),
    ));
}

pub fn play_ui_sound(
    commands: &mut Commands,
    bank: &SoundBank,
    state: &SoundEngineState,
    kind: UiSoundKind,
) {
    let vol = state.effective_volume(SoundChannel::Ui);
    if vol <= 0.001 {
        return;
    }
    let handle = match kind {
        UiSoundKind::Hover => bank.ui_hover.clone(),
        UiSoundKind::Click => bank.ui_click.clone(),
        UiSoundKind::Equip => bank.ui_equip.clone(),
    };
    commands.spawn((
        AudioPlayer::new(handle),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
    ));
}

pub fn play_memory_flip_sound(
    commands: &mut Commands,
    bank: &SoundBank,
    state: &SoundEngineState,
    matched: bool,
) {
    let vol = state.effective_volume(SoundChannel::Sfx);
    if vol <= 0.001 {
        return;
    }
    let handle = if matched {
        bank.memory_flip_match.clone()
    } else {
        bank.memory_flip_miss.clone()
    };
    commands.spawn((
        AudioPlayer::new(handle),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
    ));
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SoundEngineState>()
            .add_systems(Startup, init_sound_bank_system)
            .add_systems(Update, sync_ambient_music_volume_system);
    }
}

fn init_sound_bank_system(
    mut commands: Commands,
    mut audio_assets: ResMut<Assets<AudioSource>>,
    sound_state: Res<SoundEngineState>,
) {
    let bank = SoundBank::build(&mut audio_assets);
    let music_vol = sound_state.effective_volume(SoundChannel::Music);
    commands.spawn((
        AmbientMusicMarker,
        AudioPlayer::new(bank.ambient_music.clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(music_vol)),
    ));
    commands.insert_resource(bank);
}

fn sync_ambient_music_volume_system(
    mut last_vol: Local<Option<f32>>,
    sound_state: Res<SoundEngineState>,
    mut sinks: Query<&mut AudioSink, With<AmbientMusicMarker>>,
) {
    let target = sound_state.effective_volume(SoundChannel::Music);
    if last_vol.is_some_and(|v| (v - target).abs() < 0.001) {
        return;
    }
    for mut sink in &mut sinks {
        sink.set_volume(Volume::Linear(target));
        *last_vol = Some(target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_and_payload_are_valid() {
        let wav = build_gather_wav();
        assert!(wav.len() > 44);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");
        let data_bytes = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        assert_eq!(data_bytes as usize + 44, wav.len());
    }

    #[test]
    fn all_synthesized_sounds_contain_nonzero_audio() {
        let clips = [
            build_gather_wav(),
            build_swing_wav(),
            build_token_pickup_wav(),
            build_sell_honey_wav(),
            build_gate_open_wav(),
            build_ability_bomb_wav(),
            build_ability_bolt_wav(),
            build_ability_buff_wav(),
            build_convert_tick_wav(),
            build_success_wav(),
            build_hit_wav(),
            build_hurt_wav(),
            build_sprinkler_place_wav(),
            build_quest_complete_wav(),
            build_meteor_impact_wav(),
            build_memory_flip_wav(true),
            build_memory_flip_wav(false),
            build_ant_wave_wav(),
            build_ui_hover_wav(),
            build_ui_click_wav(),
            build_ui_equip_wav(),
            build_ambient_wav(),
        ];
        for wav in clips {
            let has_signal = wav[44..]
                .chunks_exact(2)
                .any(|c| i16::from_le_bytes([c[0], c[1]]) != 0);
            assert!(has_signal);
        }
    }

    #[test]
    fn sound_channel_volumes_clamp_and_respect_mute() {
        let mut s = SoundEngineState::default();
        let master = s.channel_volume(SoundChannel::Master);
        let sfx = s.channel_volume(SoundChannel::Sfx);
        assert!((s.effective_volume(SoundChannel::Sfx) - master * sfx).abs() < 1e-5);

        s.adjust_channel_volume(SoundChannel::Music, 0.25);
        assert!(s.channel_volume(SoundChannel::Music) <= 1.0);
        s.adjust_channel_volume(SoundChannel::Ui, -2.0);
        assert_eq!(s.channel_volume(SoundChannel::Ui), 0.0);

        s.set_muted(true);
        assert_eq!(s.effective_volume(SoundChannel::Master), 0.0);
        assert_eq!(s.effective_volume(SoundChannel::Sfx), 0.0);
    }
}
