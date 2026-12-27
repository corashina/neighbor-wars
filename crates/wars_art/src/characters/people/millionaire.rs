//! The millionaire: all shoulders and hair, on legs that nobody paid for.

use super::*;

pub const MILLIONAIRE: Rig = Rig {
    waist: vec3(0.0, 0.70, 0.0),
    neck: vec3(0.0, 1.36, 0.05),
    eyes: vec3(0.083, 1.565, 0.195),
    shoulder: vec3(0.365, 1.20, 0.0),
    arm: (0.29, 0.30),
    hip: vec3(0.095, 0.66, 0.0),
    ankle: 0.08,
    cuff: 0.10,
    sole: (0.30, 0.11),
    tool: vec3(-0.365, 0.61, 0.0),
    sway: ("hair", HEAD, vec3(0.0, 1.70, 0.02)),
    extra: ("brows", HEAD, vec3(0.0, 1.655, 0.18)),
    mouth: vec3(0.0, 1.430, 0.20),
    ear: vec3(0.190, 1.53, 0.03),
    crown: vec3(0.17, 1.74, 0.08),
    clear: 0.0,
    belly: 0.42,
    back: 0.195,
    shut: 1.15,
    jaw: 1.0,
};

pub fn millionaire() -> Mesh {
    let rig = &MILLIONAIRE;
    let mut m = Mesh::new();
    let skin = pal::SKIN_BROWN.mix(pal::SKIN_TAN, 0.15);
    let lips = skin.mix(pal::DOOR_RED, 0.55);
    let suit = pal::WALL_LILAC;
    let gold = shiny(pal::PIPE_GAS);
    // Only he wears a pattern: stripes with flowers, like old wallpaper.
    let brocade = Surface::new(suit, Material::Paper);
    // An upside-down triangle.
    let trunk = refine(
        &[
            [0.53, 0.10, 0.10, 0.0, 0.0],
            [0.57, 0.200, 0.190, 0.0, 0.0],
            [0.72, 0.205, 0.195, 0.0, 0.0],
            [0.90, 0.265, 0.240, 0.0, 0.015],
            [1.08, 0.340, 0.285, 0.0, 0.02],
            [1.21, 0.350, 0.240, 0.0, 0.0],
            [1.30, 0.210, 0.170, 0.0, 0.01],
            [1.36, 0.08, 0.08, 0.0, 0.03],
        ],
        10,
    );
    let mut body = Mesh::new();
    body.loft(&trunk, 16, brocade.joint(BODY), &|r, q| {
        if r >= 5 && (3..5).contains(&q) {
            pal::ROOF_PLUM
        } else if r <= 1 {
            suit.shade(0.7)
        } else {
            suit
        }
    });
    m.append(&body);
    // Tails of the jacket, and three gold buttons.
    band(
        &mut m,
        [0.66, 0.245, 0.225, 0.0, 0.0],
        0.11,
        brocade.joint(BODY),
    );
    for (x, y) in [(0.06f32, 0.74), (0.065, 0.86), (0.07, 0.98)] {
        m.patch(
            &body,
            vec3(-x, y, 0.0),
            Vec3::NEG_Z,
            (1, 7),
            (0.010, 0.012),
            gold.joint(BODY),
            &|p| p * 0.024,
        );
    }
    // Fluffy collar down to the chest.
    let stole: Vec<Vec3> = (0..10)
        .map(|j| {
            let (s, c) = (TAU * j as f32 / 10.0).sin_cos();
            vec3(0.215 * c, 1.27 - 0.075 * s, 0.02 + 0.215 * s)
        })
        .collect();
    m.hoop(&stole, 0.088, 7, fur(pal::TRIM_CREAM).joint(BODY));
    // A chain with a coin as big as a plate.
    let chain: Vec<Vec3> = (0..10)
        .map(|j| {
            let (s, c) = (TAU * j as f32 / 10.0).sin_cos();
            vec3(0.17 * c, 1.18 - 0.15 * s, 0.07 + 0.255 * s)
        })
        .collect();
    m.hoop(&chain, 0.020, 4, gold.joint(BODY));
    let coin = toward(vec3(0.0, -0.1, 1.0));
    for (r, dz, c) in [
        (0.090f32, 0.0, pal::PIPE_GAS),
        (0.062, 0.022, pal::MONEY),
        (0.030, 0.038, pal::PIPE_COPPER),
    ] {
        m.dome(
            vec3(0.0, 0.975, 0.315 + dz),
            vec3(r, 0.024, r),
            coin,
            HALF,
            (2, 10),
            gold.joint(BODY).color(c),
        );
    }

    face(
        &mut m,
        rig,
        Face {
            middle: vec3(0.0, 1.53, 0.050),
            r: vec3(0.165, 0.195, 0.160),
            skull: Skull {
                crown: 0.05,
                jaw: -0.45,
                chin: 0.10,
                ..Skull::BALL
            },
            skin,
            blush: 0.45,
            nose: &[
                (vec3(0.0, 1.560, 0.195), 0.018),
                (vec3(0.0, 1.515, 0.255), 0.022),
                (vec3(0.0, 1.512, 0.305), 0.013),
            ],
            flat: 1.0,
            ears: 0.8,
            // Lips for a small kiss into the air, or for a no.
            beard: Some((
                vec3(0.0, 1.426, 0.182),
                vec3(0.036, 0.020, 0.026),
                paint(lips).joint(MOUTH),
            )),
            mouth: Mouth {
                half: 0.026,
                tall: 0.006,
                smile: 0.0,
                slant: 0.0,
                lip: Some(lips),
                teeth: &[],
            },
        },
    );
    // Sunglasses, also at night. The outer ends go up like the eyes of a cat.
    let from = m.vertices.len();
    frames(&mut m, rig, [0.082, 0.082], 9, 0.014, gold);
    for i in 0..2 {
        m.dome(
            sided(rig.eyes, i) + Vec3::Z * 0.020,
            vec3(0.080, 0.036, 0.080),
            toward(vec3(0.22 * side(i), 0.0, 1.0)),
            HALF,
            (2, 10),
            shiny(pal::EYE_DARK).joint(HEAD),
        );
        m.dome(
            sided(rig.eyes, i) + vec3(-0.026, 0.030, 0.048),
            vec3(0.024, 0.006, 0.012),
            toward(vec3(0.22 * side(i), 0.3, 1.0)) * Quat::from_rotation_y(0.7),
            HALF,
            (1, 6),
            glow(pal::BLOSSOM).joint(HEAD),
        );
    }
    let eyes = rig.eyes;
    m.bend_from(from, |p| {
        let out = (p.x.abs() - eyes.x).max(-0.05) * (p.z * 8.0 - 0.5).clamp(0.0, 1.0);
        p.with_y(eyes.y + (p.y - eyes.y) * 0.70 + 0.45 * out)
    });
    let hair = fur(pal::HAIR_GREY);
    brows(
        &mut m,
        vec3(0.085, 1.680, 0.205),
        0.050,
        0.016,
        [0.35, -0.15],
        fur(pal::HAIR_DARK).joint(EXTRA),
    );
    m.ball(
        vec3(0.0, 1.60, -0.035),
        vec3(0.176, 0.165, 0.150),
        Quat::IDENTITY,
        5,
        hair.joint(HEAD),
    );
    // Whipped up in three storeys, with a curl at the end.
    let from = m.vertices.len();
    let ring = |y: f32, r: f32| disc(y, r, 0.0, 0.02);
    m.loft(
        &[
            ring(1.655, 0.10),
            ring(1.665, 0.185),
            ring(1.720, 0.225),
            ring(1.775, 0.190),
            ring(1.785, 0.165),
            ring(1.835, 0.185),
            ring(1.885, 0.150),
            ring(1.895, 0.125),
            ring(1.945, 0.148),
            ring(2.000, 0.115),
            ring(2.045, 0.075),
            ring(2.055, 0.0),
        ],
        13,
        hair.joint(SWAY),
        &|r, _| {
            if r % 3 == 0 {
                pal::WALL_LILAC.mix(pal::HAIR_GREY, 0.35)
            } else {
                pal::HAIR_GREY
            }
        },
    );
    m.bend_from(from, |p| {
        let up = (p.y - 1.68).max(0.0);
        let a = p.z.atan2(p.x);
        // The tiers climb like a spiral stair, and the top leans forward.
        p + vec3(
            0.5 * up * up,
            0.035 * (a + 1.2).sin() * (1.0 - 1.5 * up),
            1.6 * up * up,
        )
    });
    contact(&mut m, 0.45);

    limbs(
        &mut m,
        rig,
        &Limbs {
            sleeve: Sleeve {
                r: (0.128, 0.088, 0.084),
                long: 0.62,
                cloth: brocade,
                cuff: pal::EYE_WHITE,
                skin: paint(skin),
                wrist: 0.044,
            },
            stripe: suit,
            hand: 1.0,
            curl: 0.2,
            leg: (0.092, 0.052),
            trousers: paint(suit.shade(0.7)),
            bands: [suit.shade(0.7); 4],
            shoe: shiny(pal::EYE_WHITE),
            sole: &[
                (-0.12, 0.0, 0.03),
                (-0.11, 0.055, 0.085),
                (-0.02, 0.072, 0.115),
                (0.08, 0.078, 0.085),
                (0.20, 0.060, 0.065),
                (0.30, 0.022, 0.060),
                (0.32, 0.0, 0.05),
            ],
        },
    );
    m
}
