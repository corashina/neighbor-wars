use std::f32::consts::FRAC_PI_2;

use wars_levels::Side::{East, North, South, West};

use super::*;

/// Teal boards and a rusty roof on a fresh morning: a garden shed with somebody living in it. Tools
/// and flower pots stand in every room.
pub fn garden_shed(house: &House) -> Home {
    let grounds = Grounds {
        lawn: (p::GRASS.shade(0.95), p::GRASS.mix(p::GRASS_TIP, 0.45)),
        between: Between::Patched,
        way: Way::Unfinished,
        ..Grounds::default()
    };
    let mut s = Site::new(
        house,
        crook(house, (0.035, 0.012), 0.014, 0.025, 0.2),
        grounds,
    );
    s.coat(
        "shed",
        Coat {
            wall: (p::WALL_TEAL, BOARDS),
            roof: (p::ROOF_BRICK, BOARDS),
            shutters: Some(p::WALL_BUTTER),
            ..Coat::default()
        },
    );
    s.home.age = 0.85;
    let w = s.wing("shed");
    let rust = boards(p::ROOF_BRICK);
    let style = Style {
        wall: boards(p::WALL_BUTTER),
        roof: rust,
        trim: p::TRIM_CREAM,
    };
    s.fit(w.eaves(0.42, rust, p::TRIM_CREAM));
    s.roof(&w, w.cover(0.42, rust, paint(p::PIPE_COPPER.shade(0.8))));
    s.fit(w.corners(0.14, paint(p::TRIM_CREAM), false));
    for end in [1.0, -1.0] {
        s.fit(w.gable(end, boards(p::WALL_BUTTER)));
    }
    s.fit(w.gable_timbers(p::TRIM_CREAM));
    for door in w.doors() {
        s.fit([w.porch(door, 1.8, &style), w.lantern(door, 0.8)]);
    }
    let ridge = w.top + w.block.roof.height;
    s.fit([fitting(
        Shape::new()
            .stick(
                w.at(0.0, ridge, 2.8),
                w.at(0.0, ridge + 0.9, 2.8),
                0.05,
                1.0,
                shiny(p::METAL_DARK),
            )
            .with(&cockerel(), w.at(0.0, ridge + 0.85, 2.8), 0.5)
            .done(),
        w.at(0.0, ridge - 0.1, 2.8),
    )]);
    // Boards that were mended, with whatever was at hand.
    for (across, y, color) in [(-3.45, 1.5, p::WOOD_LIGHT), (3.5, 0.9, p::WALL_CORAL)] {
        let at = |dy: f32, dx: f32| w.at(w.s + 0.04, y + dy, across + dx);
        s.fit([fitting(
            Shape::new()
                .slab(at(0.14, 0.0), v(0.7, 0.2, 0.05), wood(color))
                .slab(at(-0.14, 0.06), v(0.8, 0.18, 0.06), wood(color.shade(0.85)))
                .done(),
            w.at(w.s - 0.02, y, across),
        )]);
    }
    let plank = (p::WOOD_LIGHT.shade(1.05), BOARDS);
    s.dens(
        0.1,
        vec![
            (
                "shed.s0.den",
                (p::WALL_CORAL.mix(p::PAPER, 0.5), BOARDS),
                |d| {
                    d.wall(West, 1.5, sofa(1.8, p::WALL_BUTTER))
                        .wall(North, -2.4, secret_stove())
                        .wall(North, -2.3, letters())
                        .wall(North, -3.5, lamp(p::DOOR_RED))
                        .wall(East, 0.35, shelf(0.9, false))
                        .stand(-2.4, 1.4, 0.0, rug(2.0, 1.5, p::WALL_TEAL))
                        .stand(-2.55, 1.5, FRAC_PI_2, coffee_table(p::WALL_MINT))
                        .ceiling(-0.8, 1.4, pendant(p::WALL_TEAL))
                },
            ),
            (
                "shed.s0.kitchen",
                (p::WALL_BUTTER.mix(p::PAPER, 0.3), BOARDS),
                |d| {
                    d.wall(North, -2.0, counter(1.8, p::WALL_CORAL))
                        .wall(South, -3.45, fridge(p::WALL_MINT))
                        .wall(South, -2.1, shelf(1.4, true))
                        .wall(East, -0.72, plant(0.9))
                        .ceiling(-1.8, -1.7, pendant(p::DOOR_RED))
                },
            ),
            ("shed.s0.bedroom", plank, |d| {
                d.wall(North, 3.2, bed(1.2, p::WALL_TEAL))
                    .wall(North, 1.75, shelf(0.9, true))
                    .wall(South, 3.5, sacks(p::ROOT))
                    .wall(South, 1.4, crates())
                    .ceiling(2.4, 1.3, pendant(p::MONEY))
            }),
            ("shed.s0.bathroom", plank, |d| {
                d.wall(North, 3.0, bath())
                    .wall(North, 1.4, toilet())
                    .wall(South, 3.55, barrel())
                    .wall(South, 2.5, shelf(0.9, true))
                    .ceiling(2.4, -1.7, pendant(p::WALL_MINT))
            }),
        ],
    );
    s.finish(|room| {
        let plain = Finish {
            trim: p::WOOD_DARK,
            moulding: false,
            ..Finish::default()
        };
        let with = |windows| Finish {
            windows,
            ..Finish::default()
        };
        match room {
            "shed.s0.kitchen" => with(Hanging::Blind(p::WALL_TEAL)),
            "shed.s0.den" => with(Hanging::Curtains(p::WALL_TEAL)),
            _ => plain,
        }
    });
    s.put(vegetables(3.6, 2.4), 8.2, 0.2, 1.52);
    s.put(scarecrow(), 8.2, 3.0, 0.3);
    s.put(pots(), 2.4, 3.6, 0.2);
    s.put(logs(), -5.2, -1.4, 1.57);
    s.put(barrel_of_rain(), -4.6, 2.4, 0.0);
    s.home
}

fn cockerel() -> Mesh {
    let tin = shiny(p::MONEY);
    Shape::new()
        .blob(v(0.0, 0.16, 0.0), v(0.2, 0.12, 0.05), tin)
        .stick(v(0.12, 0.2, 0.0), v(0.22, 0.42, 0.0), 0.1, 0.8, tin)
        .sheet(
            [
                v(-0.12, 0.14, 0.0),
                v(-0.1, 0.24, 0.0),
                v(-0.3, 0.52, 0.0),
                v(-0.42, 0.3, 0.0),
            ],
            tin,
        )
        .stick(
            v(0.26, 0.4, 0.0),
            v(0.36, 0.36, 0.0),
            0.05,
            0.3,
            paint(p::PIPE_COPPER),
        )
        .slab(v(0.21, 0.47, 0.0), v(0.12, 0.08, 0.03), paint(p::DOOR_RED))
        .done()
}

fn barrel_of_rain() -> Mesh {
    let mut m = barrel().mesh;
    m.append(
        &Shape::new()
            .drum(v(0.0, 0.8, 0.0), 0.27, 0.05, 8, shiny(p::WINDOW_GLASS))
            .done(),
    );
    m
}
