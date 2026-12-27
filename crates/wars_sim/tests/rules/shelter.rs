//! Under shelter nothing breaks a house, and what was about to fall waits.

use wars_core::BurstKind;
use wars_sim::{Burst, Intent, Owner, RoomState, RoomStatus, STEP, Sim, Vector};

const YOU: Owner = Owner::You;

fn wait(sim: &mut Sim, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize {
        sim.step(&Intent::default());
    }
}

/// Everything heavy that the game has, at one room.
fn storm(sim: &mut Sim, room: usize) {
    let (min, max) = (sim.rooms()[room].min, sim.rooms()[room].max);
    let middle = (min + max) / 2.0;
    let wall = Vector::new(middle.x, 1.4, max.z);
    sim.soak(wall, 3.0, 5.0);
    sim.hit(wall, -Vector::Z, 60_000.0);
    sim.explode(wall.with_y(0.2), 1.5, 1.0);
    for kind in BurstKind::ALL {
        sim.burst(Burst {
            kind,
            owner: Owner::Neighbour,
            at: wall,
        });
    }
    sim.burn(wall + Vector::Z * 3.0, wall);
    sim.undermine(YOU, max.with_y(0.0), 0.0, 3.0);
    sim.turn_to_mud(max.with_y(0.0), 3.5);
    sim.flood(max.with_y(0.0), 3.5, 3.0);
}

#[test]
fn nothing_breaks_a_house_under_shelter_and_its_cracking_room_falls_afterwards() {
    let campaign = wars_levels::campaign().expect("levels load");
    let mut sim = Sim::new([&campaign.houses[1]; 2], &campaign.rules);
    let low = (0..sim.rooms().len())
        .find(|&r| sim.rooms()[r].owner == YOU && sim.rooms()[r].min.y < 0.5)
        .expect("a room");
    let corner = sim
        .corner(YOU, sim.rooms()[low].max)
        .expect("a standing corner");
    sim.undermine(YOU, corner, 0.0, 3.0);
    wait(&mut sim, 1.0);
    let cracking = |sim: &Sim| {
        let left = |r: &RoomState| match r.status {
            RoomStatus::Cracking { left } => Some(left),
            _ => None,
        };
        sim.rooms().iter().filter_map(left).collect::<Vec<_>>()
    };
    let left = cracking(&sim);
    assert!(!left.is_empty());

    sim.shelter(YOU, true);
    let before = sim.damage_share(YOU);
    let standing = |sim: &Sim| {
        let pieces = 0..sim.pieces().len();
        pieces.filter(|&i| sim.piece_stands(i)).count()
    };
    let pieces = standing(&sim);
    for _ in 0..5 {
        storm(&mut sim, low);
        wait(&mut sim, 2.0);
    }
    assert_eq!(standing(&sim), pieces);
    assert_eq!(sim.damage_share(YOU), before);
    assert_eq!(cracking(&sim), left, "it waits");

    sim.shelter(YOU, false);
    wait(&mut sim, 8.0);
    assert!(cracking(&sim).is_empty());
    assert!(sim.damage_share(YOU) > before + 0.05);
    let after = sim.damage_share(YOU);
    storm(&mut sim, low);
    wait(&mut sim, 6.0);
    assert!(sim.damage_share(YOU) > after, "and it breaks as before");
}
