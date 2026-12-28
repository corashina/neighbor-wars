//! The special move of a neighbour is a number in a circus: a drum roll, a crash of the cymbal, and
//! some hands that clap for whoever spoils it. Nothing else in the game drums.

use super::fight::{bubble, mode};
use super::machines::slide;
use super::support::{clap, pluck};
use crate::dsp::*;
use std::f32::consts::TAU;

/// One stroke on a toy drum. Its skin has a note, so that nobody takes a roll for hail.
fn drum(b: &mut [f32], rng: &mut Rng, at: f32, high: f32, gain: f32) {
    let skin = [
        mode(236.0 * high, 0.1, 1.0),
        mode(376.0 * high, 0.08, 0.8),
        mode(545.0 * high, 0.05, 0.6),
        mode(820.0 * high, 0.03, 0.3),
    ];
    strike(b, at, &skin, 0.7 * gain);
    // The wires under it rattle.
    let wires = Biquad::band_pass(1900.0 * high, 0.6);
    puff(b, rng, at, wires, 0.0006, 0.06, 0.8 * gain);
}

/// The big drum. The upper two notes are for small speakers.
fn boom(b: &mut [f32], at: f32, gain: f32) {
    thump(b, at, 210.0, 72.0, 0.3, 1.1 * gain);
    strike(
        b,
        at,
        &[mode(190.0, 0.16, 0.6), mode(410.0, 0.06, 0.5)],
        gain,
    );
}

/// Somebody is up to something big: "rap! ra-ta-BOOM".
pub fn warns(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(0.8);
    for (at, high, gain) in [(0.0, 1.0, 1.0), (0.2, 1.0, 0.6), (0.29, 1.06, 0.75)] {
        drum(&mut b, rng, at, high, gain);
    }
    drum(&mut b, rng, 0.4, 1.12, 1.0);
    boom(&mut b, 0.4, 0.7);
    b
}

/// The roll, until the move begins. The director plays it louder, faster and higher the less time is
/// left. Loops.
pub fn rolls(rng: &mut Rng) -> Vec<f32> {
    const STROKES: usize = 20;
    const EVERY: f32 = 0.055;
    let mut b = silence(EVERY * STROKES as f32 + 0.15);
    for i in 0..STROKES {
        // Two hands, and each fourth stroke is a little harder.
        let hand = if i % 2 == 0 { 1.0 } else { 1.04 };
        let hard = if i % 4 == 0 { 1.0 } else { 0.72 };
        let gain = hard * rng.range(0.85, 1.0);
        drum(&mut b, rng, i as f32 * EVERY, hand, gain);
    }
    // The last strokes ring on into the first ones.
    let rest = b.split_off(samples(EVERY * STROKES as f32));
    mix(&mut b, &rest, 0.0, 1.0);
    b
}

/// A hit spoils the roll: it stumbles, a stick falls down, and the air goes out of it:
/// "brrap-rap, rap... tock-tock, pffeeew".
pub fn delayed(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.35);
    let (mut at, mut wait, mut high) = (0.0, 0.05, 1.15);
    while at < 0.42 {
        drum(&mut b, rng, at, high, 0.9);
        at += wait;
        wait *= 1.4;
        high *= 0.9;
    }
    for (at, gain) in [(0.45, 1.0), (0.57, 0.7), (0.65, 0.45), (0.7, 0.3)] {
        let stick = [mode(910.0, 0.05, 1.0), mode(2230.0, 0.025, 0.4)];
        strike(&mut b, at, &stick, 0.7 * gain);
    }
    // The mouth of a balloon flaps, and slower and slower.
    let rubber = [1.0, 0.6, 0.5, 0.25, 0.15];
    slide(&mut b, 0.5, 0.8, (520.0, 120.0), &rubber, |k| {
        let flaps = 0.6 + 0.4 * (TAU * 15.0 * k * (1.0 - 0.35 * k)).cos();
        0.42 * (k / 0.1).min(1.0) * (1.0 - k).powf(0.6) * flaps
    });
    let air = Biquad::band_pass(1500.0, 0.7);
    puff(&mut b, rng, 0.5, air, 0.05, 0.7, 0.4);
    b
}

/// Here it comes: "ba-DUM-tshh".
pub fn starts(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(0.95);
    drum(&mut b, rng, 0.0, 1.1, 0.8);
    boom(&mut b, 0.1, 0.85);
    // A cymbal without its highest part, which would hurt.
    for (hz, decay, gain) in [(3600.0, 0.75, 1.1), (1700.0, 0.4, 0.7)] {
        let brass = Biquad::band_pass(hz, 0.6);
        puff(&mut b, rng, 0.2, brass, 0.001, decay, gain);
    }
    let plate = [523.0, 787.0, 1130.0, 1610.0].map(|hz| mode(hz, 0.4, 0.12));
    strike(&mut b, 0.2, &plate, 1.0);
    fade_out(&mut b, 0.1);
    b
}

/// You have spoiled it for good: four bright notes in F major, and a few people clap.
pub fn stopped(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.25);
    bubble(&mut b, 0.0, 420.0, 0.09, 0.7);
    for (i, hz) in [698.46, 880.0, 1046.5, 1396.9].into_iter().enumerate() {
        let from = samples(0.08 + 0.085 * i as f32);
        pluck(&mut b[from..], hz, if i == 3 { 0.7 } else { 0.3 }, 0.5);
    }
    for i in 0..13 {
        let from = samples(0.38 + 0.055 * i as f32 + rng.range(0.0, 0.03));
        let gain = rng.range(0.45, 0.8) * (1.0 - i as f32 / 18.0);
        clap(&mut b[from..], rng, gain);
    }
    fade_out(&mut b, 0.1);
    b
}
