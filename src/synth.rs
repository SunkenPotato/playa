use core::f32::consts::PI;

use libm::{expf, sinf, tanhf};

const SAMPLE_RATE: f32 = 44_100.0;
const LOUDNESS: f32 = 1.0;
const START_FREQ: f32 = 800.0;
const END_FREQ: f32 = 45.0;

const AMP_DECAY: f32 = 0.20;

const PITCH_DECAY: f32 = 0.03;

pub fn kick(sample: usize) -> i16 {
    const SAMPLE_RATE: f32 = 44100.0;

    let t = sample as f32 / SAMPLE_RATE;

    let amp = expf(-t / 0.25);

    let phase = 2.0 * PI * (45.0 * t + (180.0 - 45.0) * 0.05 * (1.0 - expf(-t / 0.05)));

    let y = (sinf(amp * phase)) * 2.0;
    let y = tanhf(y);

    (y * i16::MAX as f32) as i16
}
