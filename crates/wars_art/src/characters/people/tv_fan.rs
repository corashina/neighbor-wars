//! The TV fan: a quilt with a pair of headphones on top.

use super::*;

pub const TV_FAN: Rig = Rig {
    waist: vec3(0.0, 0.50, 0.0),
    neck: vec3(0.0, 1.03, 0.04),
    eyes: vec3(0.108, 1.262, 0.170),
    shoulder: vec3(0.235, 0.92, 0.0),
    arm: (0.24, 0.26),
    hip: vec3(0.115, 0.47, 0.0),
    ankle: 0.09,
    cuff: 0.12,
    sole: (0.25, 0.12),
    tool: vec3(-0.235, 0.42, 0.0),
    sway: ("quilt", BODY, vec3(0.0, 0.98, -0.05)),
    extra: ("brows", HEAD, vec3(0.0, 1.40, 0.18)),
    mouth: vec3(0.0, 1.110, 0.22),
    ear: vec3(0.305, 1.25, 0.02),
    crown: vec3(0.14, 1.48, 0.08),
    clear: 0.0,
    belly: 0.36,
    back: 0.44,
    shut: 1.75,
    jaw: 1.0,
};

pub fn tv_fan() -> Mesh {
    let rig = &TV_FAN;
    let mut m = Mesh::new();
    let skin = pal::SKIN_PEACH.mix(pal::EYE_WHITE, 0.25);
    let (a, b) = (pal::WALL_SKY, pal::TRIM_CREAM);
    let stripe = |q: usize| if q.is_multiple_of(2) { a } else { b };
    let trunk = refine(
        &[
            [0.38, 0.08, 0.08, 0.0, 0.0],
            [0.42, 0.215, 0.205, 0.0, 0.0],
            [0.56, 0.262, 0.262, 0.0, 0.03],
            [0.72, 0.250, 0.250, 0.0, 0.04],
            [0.88, 0.205, 0.170, 0.0, 0.0],
            [0.98, 0.125, 0.11, 0.0, 0.0],
            [1.05, 0.06, 0.06, 0.0, 0.02],
        ],
        8,
    );
    m.loft(&trunk, 20, paint(b).joint(BODY), &|_, q| stripe(q));
    // A quilt sewn from everything that was left over.
    let patches = [
        pal::DOOR_RED,
        pal::WALL_BUTTER,
        pal::WALL_TEAL,
        pal::BLOSSOM,
        pal::HAY,
    ];
    m.coat(
        &[
            [0.15, 0.500, 0.430, 0.0, -0.02],
            [0.32, 0.465, 0.390, 0.0, -0.03],
            [0.55, 0.420, 0.345, 0.0, -0.03],
            [0.77, 0.370, 0.295, 0.0, -0.025],
            [0.96, 0.285, 0.230, 0.0, -0.02],
            [1.05, 0.165, 0.160, 0.0, 0.0],
        ],
        open_front(1.12),
        0.04,
        9,
        felt(pal::DOOR_RED).joint(SWAY),
        &|r, q| patches[(r * 3 + q * 2 + q / 4) % patches.len()],
    );
    // Rolled up around the neck.
    let scarf: Vec<Vec3> = (0..10)
        .map(|j| {
            let (s, c) = (TAU * j as f32 / 10.0).sin_cos();
            vec3(0.205 * c, 1.02 - 0.055 * s, 0.015 + 0.185 * s)
        })
        .collect();
    m.hoop(&scarf, 0.055, 6, felt(pal::DOOR_RED).joint(BODY));

    face(
        &mut m,
        rig,
        Face {
            middle: vec3(0.0, 1.235, 0.030),
            r: vec3(0.232, 0.190, 0.185),
            // Whoever looks at a screen for long enough becomes one.
            skull: Skull {
                square: 0.9,
                ..Skull::BALL
            },
            skin,
            blush: 0.4,
            nose: &[
                (vec3(0.0, 1.200, 0.20), 0.020),
                (vec3(0.0, 1.190, 0.224), 0.024),
            ],
            flat: 1.4,
            ears: 1.0,
            beard: None,
            mouth: Mouth {
                half: 0.030,
                tall: 0.022,
                smile: 0.0,
                slant: 0.0,
                lip: Some(skin.mix(pal::BLUSH, 0.5)),
                teeth: &[],
            },
        },
    );
    eyes(
        &mut m,
        rig,
        Eyes {
            r: [0.092, 0.096],
            pupil: 0.20,
            cross: 0.14,
            lid: skin.mix(pal::ROOF_PLUM, 0.40),
            open: [1.2; 2],
            under: Eyes::BAGS,
            ..Eyes::ROUND
        },
    );
    // Square eyes need square glasses.
    frames(&mut m, rig, [0.142, 0.142], 4, 0.017, shiny(pal::EYE_DARK));
    let hair = fur(pal::HAIR_DARK);
    brows(
        &mut m,
        vec3(0.105, 1.408, 0.200),
        0.060,
        0.016,
        [-0.35, 0.35],
        hair.joint(EXTRA),
    );
    m.ball(
        vec3(0.0, 1.30, -0.045),
        vec3(0.218, 0.185, 0.150),
        Quat::IDENTITY,
        6,
        hair.joint(HEAD),
    );
    for (x, lean, h) in [
        (0.10f32, 0.7, 0.12),
        (0.03, 0.2, 0.15),
        (-0.05, -0.5, 0.13),
        (-0.12, -1.0, 0.09),
    ] {
        let c = vec3(x, 1.42, 0.05);
        m.limb(
            &[
                (c, 0.050),
                (c + vec3(lean * h * 0.4, h * 0.55, 0.02), 0.036),
                (c + vec3(lean * h, h, 0.05), 0.005),
            ],
            5,
            hair.joint(HEAD),
        );
    }
    // Headphones that also receive all channels.
    let shell = shiny(pal::WALL_CORAL).joint(HEAD);
    let bow: Vec<_> = (0..7)
        .map(|j| {
            let (s, c) = (PI * j as f32 / 6.0).sin_cos();
            (vec3(0.262 * c, 1.27 + 0.235 * s, -0.01), 0.028)
        })
        .collect();
    m.limb(&bow, 5, shell);
    for i in 0..2 {
        let sx = side(i);
        let ear = sided(rig.ear, i) - Vec3::X * 0.05 * sx;
        m.limb(
            &[
                (ear - Vec3::X * 0.045 * sx, 0.092),
                (ear + Vec3::X * 0.02 * sx, 0.105),
            ],
            10,
            shell,
        );
        m.dome(
            ear + Vec3::X * 0.095 * sx,
            vec3(0.058, 0.022, 0.058),
            toward(Vec3::X * sx),
            HALF,
            (1, 9),
            glow(pal::SONAR).joint(HEAD),
        );
        let (root, tip) = (vec3(0.07 * sx, 1.50, -0.01), vec3(0.25 * sx, 1.80, -0.03));
        m.limb(
            &[(root, 0.013), (tip, 0.010)],
            4,
            shiny(pal::METAL).joint(HEAD),
        );
        m.ball(
            tip,
            Vec3::splat(0.032),
            Quat::IDENTITY,
            3,
            shiny(pal::DOOR_RED).joint(HEAD),
        );
    }
    contact(&mut m, 0.5);

    limbs(
        &mut m,
        rig,
        &Limbs {
            sleeve: Sleeve {
                r: (0.078, 0.070, 0.080),
                long: 0.58,
                cloth: paint(b),
                cuff: a,
                skin: paint(skin),
                wrist: 0.038,
            },
            stripe: a,
            hand: 0.98,
            curl: 0.95,
            leg: (0.110, 0.088),
            trousers: paint(b),
            bands: [b, a, b, a],
            shoe: felt(pal::ROOF_PLUM),
            sole: &[
                (-0.13, 0.0, 0.03),
                (-0.12, 0.070, 0.055),
                (-0.03, 0.088, 0.105),
                (0.07, 0.105, 0.140),
                (0.18, 0.108, 0.120),
                (0.24, 0.072, 0.085),
                (0.262, 0.0, 0.04),
            ],
        },
    );
    m
}
