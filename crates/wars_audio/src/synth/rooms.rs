//! The last thing that is heard from a room that its owner will miss, right after its walls are
//! down. Each of them tells in a second or two which room it was.

use super::defence::{boing, flutter};
use super::fight::bubble;
use super::gift::shell;
use super::support::{lid, pluck, sheet};
use super::voice::{AH, OO, mumble, syllable};
use crate::dsp::*;

/// Pans tumble out of a cupboard, and a lid turns on the floor: "clang-clank-cling, wowowowow".
pub fn kitchen(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.4);
    for (at, hz, gain) in [
        (0.0, 560.0, 1.0),
        (0.13, 830.0, 0.7),
        (0.22, 470.0, 0.9),
        (0.36, 690.0, 0.6),
    ] {
        sheet(&mut b, rng, at, hz, 0.5, gain);
        thump(&mut b, at, 330.0, 140.0, 0.07, 0.4 * gain);
    }
    lid(&mut b, rng, 0.5, (1010.0, 1070.0), 0.7);
    fade_out(&mut b, 0.1);
    b
}

/// The bell of an old telephone rings, slows down and goes flat: "drrrring-ing, ding... dong".
pub fn living(_rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.5);
    let (mut at, mut wait, mut sinks) = (0.0, 0.042, 1.0);
    while at < 1.1 {
        // The hammer goes to and fro between two shells.
        for third in [1.0, 1.25] {
            let bell = shell(1046.5 * third * sinks);
            strike(&mut b, at, &bell, 0.4 + 0.6 * sinks);
            at += wait;
        }
        if at > 0.4 {
            wait *= 1.45;
            sinks *= 0.9;
        }
    }
    fade_out(&mut b, 0.15);
    b
}

/// A pipe bursts: a clang, and water that hisses out under pressure and then only gurgles.
pub fn bathroom(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(2.2);
    sheet(&mut b, rng, 0.0, 390.0, 0.3, 1.0);
    thump(&mut b, 0.0, 300.0, 110.0, 0.12, 0.8);
    puff(
        &mut b,
        rng,
        0.02,
        Biquad::band_pass(3600.0, 0.6),
        0.01,
        3.5,
        0.9,
    );
    let spits = flutter(rng, 2.1, Biquad::band_pass(1500.0, 0.8), (15.0, 6.0));
    mix(&mut b, &spits, 0.03, 1.2);
    for i in 0..12 {
        let at = 0.6 + 0.12 * i as f32 + rng.range(0.0, 0.06);
        bubble(&mut b, at, rng.range(330.0, 800.0), 0.08, 0.5);
    }
    fade_out(&mut b, 0.5);
    b
}

/// Somebody snores, until the springs of the bed throw them out: "khrrrr-BOI-oi-oing".
pub fn bedroom(rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(1.25);
    let snore = mumble(rng, 38.0, 1.0, 0.4, &[syllable(0.45, OO, AH, (0.9, 1.4))]);
    mix(&mut b, &snore, 0.0, 1.6);
    for (at, hz, gain) in [(0.45, 270.0, 0.8), (0.6, 340.0, 0.5)] {
        let from = samples(at);
        boing(
            &mut b[from..],
            (hz, hz * 1.3),
            0.6,
            0.25,
            (700.0, 3400.0),
            gain,
        );
    }
    b
}

/// The owner has got used to it: two tiny notes that go up.
pub fn forgotten(_rng: &mut Rng) -> Vec<f32> {
    let mut b = silence(0.4);
    pluck(&mut b, 698.46, 0.25, 0.6);
    pluck(&mut b[samples(0.09)..], 1046.5, 0.3, 1.0);
    b
}
