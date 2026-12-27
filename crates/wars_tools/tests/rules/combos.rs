//! Coins for hitting one place with several tools.

use crate::common;

use common::{Fight, THEM, YOU};
use wars_sim::{Missile, MissileKind, Owner};
use wars_tools::{Item, Tool, Vec3};

/// Lets something of yours, or of theirs, fly straight at a wall of the other house.
fn throw(fight: &mut Fight, kind: MissileKind, owner: Owner, x: f32) {
    let side = owner.sign();
    fight.sim.launch(Missile {
        kind,
        owner,
        at: Vec3::new(x, 1.8, -5.0 * side),
        velocity: Vec3::new(0.0, 1.0, -14.0 * side),
    });
    fight.run(0.8);
}

#[test]
fn every_new_tool_at_one_place_pays_more() {
    let mut fight = Fight::at(3, &[Item::Hose]);
    let mut paid = |kind, x| {
        let before = fight.tools.earned(YOU);
        throw(&mut fight, kind, YOU, x);
        fight.tools.earned(YOU) - before
    };
    assert_eq!(paid(MissileKind::Rock, 3.0), 0, "a rock begins nothing");
    assert_eq!(paid(MissileKind::Stone, 3.0), 0);
    assert_eq!(paid(MissileKind::Stone, 3.0), 0, "the same tool");
    assert_eq!(paid(MissileKind::BowlingBall, -3.0), 0, "another place");
    assert_eq!(paid(MissileKind::Rock, 3.0), 10);
    assert_eq!(paid(MissileKind::Rock, 3.0), 0, "once in each combo");
    assert_eq!(paid(MissileKind::Potato, 3.0), 15);
    // Not only what flies counts.
    fight.look(YOU, Vec3::new(3.0, 6.0, -8.0));
    fight.people[0].intent.tool = Tool::Item(Item::Hose);
    fight.fire(YOU, 2.0);
    assert_eq!(fight.tools.earned(YOU), 50);
    fight.run(11.0);
    throw(&mut fight, MissileKind::Rock, YOU, 3.0);
    assert_eq!(fight.tools.earned(YOU), 50, "too late");
    // The neighbour has the same rule.
    throw(&mut fight, MissileKind::Stone, THEM, 3.0);
    throw(&mut fight, MissileKind::Rock, THEM, 3.0);
    assert_eq!(fight.tools.earned(THEM), 10);
}
