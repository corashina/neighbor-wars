//! The parcel on its parachute, from the moment it comes until its help is used up. What is good
//! news for you is bright and in F major, as the music of a win.

use super::defence::{cardboard, flutter};
use super::fight::{bubble, mode, whoosh};
use super::loops::air;
use super::machines::slide;
use super::support::{pluck, stab};
use crate::dsp::*;
use std::f32::consts::TAU;

const F5: f32 = 698.46;
const F6: f32 = 1396.9;
const C7: f32 = 2093.0;

/// The parachute beats in the wind, and slower and slower as it fills.
fn parachute(b: &mut [f32], rng: &mut Rng, at: f32, length: f32, gain: f32) {
    let silk = flutter(rng, length, Biquad::band_pass(1500.0, 0.6), (13.0, 6.0));
    mix(b, &silk, at, gain);
    let air = flutter(rng, length, Biquad::low_pass(500.0, 0.7), (13.0, 6.0));
    mix(b, &air, at, gain);
}

/// The shell of a small bell, as on a bicycle or in an old telephone.
pub(super) fn shell(hz: f32) -> [Mode; 3] {
    [
        mode(hz, 0.5, 1.0),
        // A second one beside it makes the bell shimmer.
        mode(hz * 1.006, 0.45, 0.5),
        mode(hz * 2.76, 0.16, 0.3),
    ]
}

/// Your parcel comes: the bell of a bicycle, "dring-DRING!", and the parachute.
pub fn comes_for_you(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(2.1);
    for (from, hz, gain) in [(0.0, F6, 0.8), (0.36, C7, 1.0)] {
        let shell = shell(hz);
        // A little wheel inside hits it again and again.
        for i in 0..6 {
            let hard = if i % 2 == 0 { 1.0 } else { 0.7 };
            strike(&mut b, from + 0.042 * i as f32, &shell, hard * gain);
        }
    }
    parachute(&mut b, rng, 0.45, 1.6, 1.6);
    b
}

/// The neighbour's parcel comes: a low reed that expects no good, "dum, dum, DUMMM", and the
/// parachute.
pub fn comes_for_them(rng: &mut Rng) -> Vec<f32> {
    // Nearly only odd overtones, which makes it hollow. Small speakers play those and not the note.
    const REED: [f32; 9] = [1.0, 0.06, 0.8, 0.05, 0.55, 0.0, 0.3, 0.0, 0.15];
    let mut b = silence(2.1);
    for at in [0.0, 0.21] {
        slide(&mut b, at, 0.14, (220.0, 220.0), &REED, |k| {
            0.45 * (1.0 - k).powf(0.5)
        });
    }
    // Down by the one step that sounds wrong, and it trembles.
    slide(&mut b, 0.42, 0.85, (155.6, 151.0), &REED, |k| {
        0.6 * (1.0 - k).powf(0.7) * (0.72 + 0.28 * (TAU * 5.5 * k).cos())
    });
    parachute(&mut b, rng, 0.45, 1.6, 1.4);
    b
}

/// It lands: a box full of things on soft grass, and the silk sinks over it.
pub fn lands(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(0.75);
    cardboard(&mut b, rng, 0.0, 215.0, 1.0);
    thump(&mut b, 0.0, 190.0, 90.0, 0.13, 0.35);
    let lawn = Biquad::low_pass(700.0, 0.7);
    puff(&mut b, rng, 0.0, lawn, 0.004, 0.12, 0.9);
    let silk = flutter(rng, 0.5, Biquad::band_pass(1300.0, 0.6), (9.0, 5.0));
    mix(&mut b, &silk, 0.14, 0.5);
    b
}

/// Somebody unwraps it: paper in two hands. Loops.
pub fn rustles(rng: &mut Rng) -> Vec<f32> {
    const LENGTH: f32 = 1.2;
    let mut b = air(rng, LENGTH, [(Biquad::band_pass(3400.0, 0.6), 0.08)]);
    for _ in 0..70 {
        // One hand after the other. Nothing is so close to the end that it is cut.
        let at = rng.range(0.0, LENGTH - 0.07);
        let hand = 0.25 + 0.75 * (TAU * 2.0 * at / LENGTH).sin().abs();
        let paper = Biquad::band_pass(rng.range(1200.0, 4800.0), 1.3);
        let (decay, gain) = (rng.range(0.008, 0.045), rng.range(0.3, 1.0));
        puff(&mut b, rng, at, paper, 0.001, decay, gain * hand);
    }
    b
}

/// It is open: the ribbon flies off, and two toy trumpets say "ta-DAA!"
pub fn opens(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.2);
    let ribbon = whoosh(rng, 0.17, 1500.0, 6000.0);
    mix(&mut b, &ribbon, 0.0, 1.5);
    let mut fanfare = silence(1.0);
    stab(&mut fanfare, &[523.25, F5], 0.11, (3600.0, 1800.0), 0.7);
    mix(&mut b, &fanfare, 0.15, 1.0);
    let mut fanfare = silence(0.9);
    let chord = [F5, F5 * 1.26, F5 * 1.498];
    stab(&mut fanfare, &chord, 0.75, (5000.0, 900.0), 1.0);
    pluck(&mut fanfare, F6 * 2.0, 0.6, 0.3);
    mix(&mut b, &fanfare, 0.3, 1.0);
    fade_out(&mut b, 0.15);
    b
}

/// It is smashed: the box is crushed, and a slide whistle goes down with all hope.
pub fn smashed(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.15);
    for (at, hz, gain) in [(0.0, 230.0, 1.2), (0.09, 185.0, 0.8)] {
        cardboard(&mut b, rng, at, hz, gain);
        thump(&mut b, at, 200.0, 85.0, 0.1, 0.5 * gain);
    }
    for _ in 0..26 {
        let (at, hz) = (0.02 + 0.34 * rng.unit(), rng.range(900.0, 3200.0));
        let (decay, gain) = (rng.range(0.015, 0.04), rng.range(0.4, 0.9));
        puff(
            &mut b,
            rng,
            at,
            Biquad::band_pass(hz, 1.6),
            0.002,
            decay,
            gain,
        );
    }
    // Two pieces, so that it hesitates in the middle.
    let pipe = [1.0, 0.0, 0.2, 0.0, 0.06];
    slide(&mut b, 0.26, 0.24, (932.0, 740.0), &pipe, |k| {
        0.6 * (1.0 - 0.3 * k)
    });
    slide(&mut b, 0.52, 0.6, (784.0, 233.0), &pipe, |k| {
        0.6 * (1.0 - k).powf(0.6) * (0.85 + 0.15 * (TAU * 4.0 * k).cos())
    });
    b
}

/// All machines get ready: they wind up together, and three catches click shut: "vrrrRRR,
/// click-clack-CLUNK".
pub fn machines(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.2);
    let motor = [1.0, 0.7, 0.6, 0.35, 0.3, 0.2, 0.15];
    for (from, to) in [(95.0, 420.0), (128.0, 566.0)] {
        slide(&mut b, 0.0, 0.62, (from, to), &motor, |k| {
            // The teeth of a ratchet, closer together towards the end.
            0.3 * (0.3 + 0.7 * k) * (0.6 + 0.4 * (TAU * 11.0 * k * (0.6 + k)).cos())
        });
    }
    for (at, hz, gain) in [(0.64, 1180.0, 0.7), (0.75, 1480.0, 0.8), (0.88, 740.0, 1.2)] {
        let catch = [
            mode(hz, 0.09, 1.0),
            mode(hz * 1.52, 0.06, 0.7),
            mode(hz * 2.7, 0.03, 0.5),
        ];
        strike(&mut b, at, &catch, 0.8 * gain);
        let click = Biquad::band_pass(3200.0, 0.8);
        puff(&mut b, rng, at, click, 0.0004, 0.012, 1.2 * gain);
    }
    thump(&mut b, 0.88, 260.0, 120.0, 0.1, 0.45);
    b
}

/// The free call: a phone on a desk rings twice, "trrrl, trrrl".
pub fn phone_rings(_rng: &mut Rng) -> Vec<f32> {
    const LENGTH: f32 = 0.34;
    let mut b = silence(0.86);
    for from in [0.0, 0.48] {
        let mut phase = 0.0_f32;
        let start = samples(from);
        for (i, s) in b[start..start + samples(LENGTH)].iter_mut().enumerate() {
            let t = i as f32 / SR;
            // Two notes take turns, too fast for a tune.
            let high = (t * 32.0) as u32 % 2 == 1;
            phase = (phase + if high { 1174.7 } else { 932.3 } / SR).fract();
            let turn = TAU * phase;
            let tone = turn.sin() + 0.3 * (turn * 3.0).sin() + 0.12 * (turn * 5.0).sin();
            let edge = (t / 0.004).min(1.0) * ((LENGTH - t) / 0.03).min(1.0);
            *s += 0.6 * tone * edge;
        }
    }
    b
}

/// A bubble of glass grows out of the lawn and closes over the house: "wooOOOP-ting".
pub fn shelter_closes(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.6);
    // Two voices a fifth apart, a little out of step, so that the wall of the bubble shimmers.
    for (hz, beats) in [(262.0, 5.0), (393.6, 6.0)] {
        slide(
            &mut b,
            0.0,
            0.72,
            (hz, hz * 2.67),
            &[1.0, 0.25, 0.1, 0.12],
            |k| {
                let shimmer = 0.8 + 0.2 * (TAU * beats * k).cos();
                0.35 * (0.35 + 0.65 * k) * shimmer * ((1.0 - k) / 0.2).min(1.0)
            },
        );
    }
    let breath = whoosh(rng, 0.72, 700.0, 2600.0);
    mix(&mut b, &breath, 0.0, 0.25);
    bubble(&mut b, 0.68, 420.0, 0.1, 0.5);
    let dome = [
        mode(F6, 0.75, 1.0),
        mode(F6 * 1.004, 0.7, 0.6),
        mode(C7, 0.55, 0.5),
        mode(F6 * 2.76, 0.2, 0.2),
    ];
    strike(&mut b, 0.72, &dome, 0.45);
    b
}

/// The bubble is gone: one small wet pop.
pub fn shelter_pops(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(0.3);
    let skin = Biquad::band_pass(2600.0, 0.8);
    puff(&mut b, rng, 0.0, skin, 0.0005, 0.02, 0.9);
    bubble(&mut b, 0.004, 480.0, 0.09, 1.0);
    // What is left of it drips.
    bubble(&mut b, 0.13, 900.0, 0.05, 0.3);
    bubble(&mut b, 0.2, 1150.0, 0.04, 0.18);
    b
}
