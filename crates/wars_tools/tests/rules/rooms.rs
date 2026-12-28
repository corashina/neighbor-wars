//! What a side feels for 60 seconds when one of its rooms has fallen.

use wars_core::RoomKind;
use wars_tools::{Event, Item, Order, Readiness, RoomMoment, STEP, Tool, Vec3};

use crate::common::{Fight, Houses, Owner, THEM, YOU};

const MIDDLE: Vec3 = Vec3::new(1.0, 4.0, 12.0);

/// Lets the tools work without the houses, which is much faster.
fn step(fight: &mut Fight) {
    let world = Houses::of(&fight.sim);
    fight.tools.step(&fight.people, &[], &world);
}

/// The share that is left of a wait of this tool of yours.
fn left(fight: &Fight, item: Item) -> Option<f32> {
    match fight.tools.readiness(YOU, item) {
        Readiness::Waiting(left) => Some(left),
        _ => None,
    }
}

/// Your tool is used once. Returns the seconds of the wait after that.
fn wait(fight: &mut Fight, item: Item) -> f32 {
    fight.tools.make_ready(YOU, item);
    fight.people[0].intent.tool = Tool::Item(item);
    let mut steps = 0;
    while left(fight, item).is_none() {
        steps += 1;
        assert!(steps < 1200, "{item:?} is never used");
        fight.people[0].intent.fire = steps % 60 < 30;
        step(fight);
    }
    fight.people[0].intent.fire = false;
    let (mut steps, mut share) = (0, 1.0);
    // The laser begins its next cut in the same step.
    while let Some(now) = left(fight, item).filter(|now| *now <= share) {
        (steps, share) = (steps + 1, now);
        step(fight);
    }
    steps as f32 * STEP
}

#[test]
fn waits_are_a_quarter_longer_without_a_kitchen_or_a_bathroom() {
    use RoomKind::{Bathroom, Kitchen};
    // Seconds that the wait of each has usually.
    for (item, room, usual) in [
        (Item::Gnomes, Kitchen, 30.0),
        (Item::Catapult, Bathroom, 75.0),
        (Item::Cannon, Bathroom, 50.0),
        (Item::Laser, Bathroom, 100.0),
        (Item::Washer, Bathroom, 95.0),
    ] {
        let with = |losses: &[(Owner, RoomKind)]| {
            let mut fight = Fight::new(&[item]);
            for (owner, kind) in losses {
                fight.tools.lose_room(*owner, *kind, MIDDLE);
            }
            wait(&mut fight, item)
        };
        let whole = with(&[]);
        let other = if room == Kitchen { Bathroom } else { Kitchen };
        assert_eq!(whole, with(&[(THEM, room), (YOU, other)]), "{item:?}");
        // Most of these waits end long after the effect, and stay as they began.
        let longer = with(&[(YOU, room)]) - whole;
        assert!((longer - usual / 4.0).abs() < 0.1, "{item:?}: {longer}");
    }
}

#[test]
fn a_wait_that_runs_stays_and_after_60_seconds_all_is_as_before() {
    let mut fight = Fight::new(&[Item::Gnomes]);
    let gnomes = |fight: &Fight| fight.tools.readiness(YOU, Item::Gnomes);
    fight.people[0].intent.tool = Tool::Item(Item::Gnomes);
    fight.people[0].intent.fire = true;
    step(&mut fight);
    fight.people[0].intent.fire = false;
    step(&mut fight);
    assert!(matches!(gnomes(&fight), Readiness::Waiting(_)));
    fight.tools.lose_room(YOU, RoomKind::Kitchen, MIDDLE);
    assert_eq!(fight.tools.room_hurts(YOU, RoomKind::Kitchen), 60.0);
    let mut told = Vec::new();
    for n in 1..=4000 {
        step(&mut fight);
        told.extend(fight.tools.events().iter().filter_map(|event| match event {
            Event::Room { moment, .. } => Some((*moment, n)),
            _ => None,
        }));
        if n == 1810 {
            assert_eq!(gnomes(&fight), Readiness::Ready, "30 seconds as always");
        }
    }
    assert_eq!(told, [(RoomMoment::Over, 3600)]);
    // It never comes back.
    fight.tools.lose_room(YOU, RoomKind::Kitchen, MIDDLE);
    assert_eq!(fight.tools.room_hurts(YOU, RoomKind::Kitchen), 0.0);
    assert!((wait(&mut fight, Item::Gnomes) - 30.0).abs() < 0.1);
}

#[test]
fn a_call_without_a_living_room_keeps_the_line_busy_for_10_more_seconds() {
    for item in [Item::Plane, Item::Hail, Item::Pizza] {
        let free_after = |lost: bool| {
            let mut fight = Fight::new(&[item]);
            if lost {
                fight.tools.lose_room(YOU, RoomKind::Living, MIDDLE);
            }
            fight.call(YOU, item, Vec3::new(0.0, 3.0, -8.0));
            // The plane is ready for the display once its load has landed, and here once it can come.
            let mut calls = 0;
            let mut steps = 0;
            while calls == 0 {
                steps += 1;
                assert!(steps < 6000, "{item:?} never comes again");
                fight.people[0].intent.fire = steps % 2 == 0;
                step(&mut fight);
                let pays = |order: &&Order| matches!(order, Order::Pay { .. });
                calls = fight.tools.orders().iter().filter(pays).count();
            }
            steps as f32 * STEP
        };
        let longer = free_after(true) - free_after(false);
        assert!((longer - 10.0).abs() < 0.1, "{item:?}: {longer}");
    }
}

#[test]
fn a_bathroom_wets_the_walls_around_it_and_a_win_ends_everything() {
    let campaign = wars_levels::campaign().expect("levels load");
    let mut fight = Fight::new(&[]);
    let place = fight.sim.key_rooms(campaign.pair(0))[0][RoomKind::Bathroom.index()];
    let room = &fight.sim.rooms()[place];
    let middle = (room.min + room.max) / 2.0;
    fight.tools.lose_room(YOU, RoomKind::Bathroom, middle);
    fight.tools.lose_room(YOU, RoomKind::Bedroom, middle);
    assert_eq!(fight.tools.down_for(YOU), 5.0);
    assert_eq!(fight.tools.down_for(THEM), 3.0);
    fight.run(STEP);
    let pieces = fight.sim.pieces().iter().enumerate();
    let wet: Vec<_> = pieces
        .filter(|(i, _)| fight.sim.piece_wet(*i) > 0.0)
        .map(|(_, piece)| piece)
        .collect();
    assert!(wet.iter().any(|piece| piece.room == place));
    assert!(wet.iter().any(|piece| piece.room != place), "beside it too");
    assert!(wet.len() * 3 < fight.sim.pieces().len(), "not everything");

    fight.tools.triumph(THEM);
    assert_eq!(fight.tools.room_hurts(YOU, RoomKind::Bathroom), 0.0);
    assert_eq!(fight.tools.down_for(YOU), 3.0);
    fight.tools.lose_room(YOU, RoomKind::Kitchen, middle);
    assert_eq!(fight.tools.room_hurts(YOU, RoomKind::Kitchen), 0.0);
}
