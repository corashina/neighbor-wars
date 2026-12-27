//! The parcel for a side that is far behind, and the time after a win.

use wars_sim::{Missile, MissileKind};
use wars_tools::{Gift, GiftState, Help, Item, Load, Person, Readiness, STEP, Tool, Use, Vec3};

use crate::common::{Fight, Owner, THEM, YOU};

/// You are so far behind that your parcel comes, and it has landed.
fn landed(items: &[Item]) -> Fight {
    let mut fight = Fight::new(items);
    fight.tools.tell_damage([0.35, 0.15]);
    fight.run(6.1);
    assert_eq!(state(&fight, YOU), Some(GiftState::Lands));
    fight
}

/// You stand beside your parcel and have opened it.
fn open(items: &[Item]) -> Fight {
    let mut fight = landed(items);
    fight.people[0].eye = Gift::place(YOU) + Vec3::new(0.0, Person::EYES, 1.2);
    fight.people[0].intent.act = true;
    fight.run(3.1);
    fight.people[0].intent.act = false;
    assert_eq!(state(&fight, YOU), Some(GiftState::Open));
    fight
}

fn pick(fight: &mut Fight, help: Help) {
    fight.people[0].intent.picks = Some(help);
    fight.run(STEP);
    fight.people[0].intent.picks = None;
}

fn state(fight: &Fight, owner: Owner) -> Option<GiftState> {
    fight.tools.gift(owner).map(|gift| gift.state)
}

#[test]
fn a_parcel_comes_once_to_a_side_that_is_20_points_behind() {
    for (owner, close, far) in [
        (YOU, [0.29, 0.1], [0.31, 0.1]),
        (THEM, [0.1, 0.29], [0.1, 0.31]),
    ] {
        let mut fight = Fight::new(&[]);
        fight.tools.tell_damage(close);
        fight.run(1.0);
        assert_eq!(state(&fight, owner), None);
        fight.tools.tell_damage(far);
        fight.run(1.0);
        let gift = fight.tools.gift(owner).expect("it comes");
        assert!(gift.at.y > 5.0);
        assert_eq!(state(&fight, owner.other()), None);
        fight.tools.hit(Load::Piano, owner.other(), gift.at);
        fight.run(5.1);
        assert_eq!(
            state(&fight, owner),
            Some(GiftState::Lands),
            "nothing hurts it in the air"
        );
        let place = Gift::place(owner);
        fight.tools.hit(Load::Rock, owner.other(), place);
        fight.run(10.0);
        assert_eq!(state(&fight, owner), None, "only one comes");
    }
}

#[test]
fn a_parcel_opens_only_while_the_key_stays_down() {
    let mut fight = landed(&[]);
    fight.people[0].eye = Gift::place(YOU) + Vec3::new(0.0, Person::EYES, 1.2);
    fight.run(STEP);
    assert_eq!(fight.tools.offer(YOU), Some(Use::Open));
    for _ in 0..2 {
        fight.people[0].intent.act = true;
        fight.run(2.8);
        assert!(fight.tools.work(YOU).is_some_and(|share| share > 0.9));
        fight.people[0].intent.act = false;
        fight.run(STEP);
        assert_eq!(fight.tools.work(YOU), None);
        assert_eq!(state(&fight, YOU), Some(GiftState::Lands));
    }
    fight.people[0].intent.act = true;
    fight.run(3.1);
    assert_eq!(state(&fight, YOU), Some(GiftState::Open));
    fight.tools.hit(Load::Piano, THEM, Gift::place(YOU));
    assert_eq!(state(&fight, YOU), Some(GiftState::Open), "too late");
}

#[test]
fn one_rock_of_the_other_side_smashes_it_and_none_of_its_own() {
    let mut fight = landed(&[]);
    let drop = |fight: &mut Fight, owner| {
        fight.sim.launch(Missile {
            kind: MissileKind::Rock,
            owner,
            at: Gift::place(YOU) + Vec3::Y * 2.0,
            velocity: Vec3::NEG_Y * 3.0,
        });
        fight.run(1.0);
    };
    drop(&mut fight, YOU);
    fight.tools.hit(Load::Piano, YOU, Gift::place(YOU));
    fight.tools.hit(Load::TennisBall, THEM, Gift::place(YOU));
    fight
        .tools
        .hit(Load::Rock, THEM, Gift::place(YOU) + Vec3::X * 0.7);
    assert!(state(&fight, YOU).is_some());
    drop(&mut fight, THEM);
    assert_eq!(state(&fight, YOU), None);
}

#[test]
fn each_help_does_what_it_says() {
    let mut fight = open(&[Item::Catapult, Item::Laser, Item::Plane]);
    for item in [Item::Catapult, Item::Laser] {
        assert!(fight.tools.helps(YOU, Help::Machines));
        let at = match fight.tools.body(YOU, item) {
            Some(body) => body.middle(),
            None => fight.tools.catapult(YOU).middle(),
        };
        while fight.tools.readiness(YOU, item) != Readiness::Broken {
            fight.tools.hit(Load::Stone, THEM, at);
        }
    }
    let warned = fight.log.len();
    pick(&mut fight, Help::Machines);
    assert_eq!(state(&fight, YOU), None);
    assert_eq!(
        fight
            .tools
            .ammo(YOU, Item::Catapult)
            .map(|[loads, most]| most - loads),
        Some(0)
    );
    fight.run(0.5);
    assert!(fight.log.len() > warned, "the laser hums at once");

    let mut fight = open(&[Item::Plane, Item::Crane]);
    assert!(!fight.tools.helps(YOU, Help::Machines));
    pick(&mut fight, Help::Machines);
    assert_eq!(
        state(&fight, YOU),
        Some(GiftState::Open),
        "that one is grey"
    );
    let usual = fight.tools.price(YOU, Item::Plane);
    pick(&mut fight, Help::Call);
    assert!(fight.tools.calls_free(YOU) && !fight.tools.calls_free(THEM));
    fight.people[0].coins = 0;
    fight.call(YOU, Item::Plane, Vec3::new(0.5, 2.5, -10.0));
    assert!(fight.tools.plane(YOU).is_some());
    assert_eq!(
        fight.tools.price(YOU, Item::Plane),
        usual,
        "only one is free"
    );

    let mut fight = open(&[]);
    assert!(!fight.tools.helps(YOU, Help::Call));
    pick(&mut fight, Help::Shelter);
    fight.run(14.8);
    assert!(fight.tools.sheltered(YOU) > 0.0);
    fight.run(0.3);
    assert_eq!(fight.tools.sheltered(YOU), 0.0);
}

#[test]
fn after_a_win_the_winner_never_waits_and_the_loser_does_nothing() {
    let items = [Item::Catapult, Item::Cannon, Item::Gnomes, Item::Plane];
    let mut fight = Fight::new(&items);
    for owner in [YOU, THEM] {
        for item in [Item::Catapult, Item::Cannon] {
            fight.tools.make_ready(owner, item);
        }
    }
    // The loser is about to throw.
    fight.look(THEM, Vec3::new(0.0, 3.0, 8.0));
    fight.people[1].intent.tool = Tool::Item(Item::Gnomes);
    fight.people[1].intent.fire = true;
    fight.run(0.5);
    let earned = fight.tools.earned(YOU);
    fight.tools.triumph(YOU);
    fight.people[1].intent.fire = false;
    let theirs = |fight: &Fight| {
        let flying = fight.sim.flying().iter();
        flying
            .filter(|one| one.missile.owner == THEM && one.lies.is_none())
            .count()
    };
    // What the catapult had begun still comes, and rolls for a while.
    fight.run(6.0);
    for _ in 0..(6.0 / STEP) as usize {
        fight.run(STEP);
        assert_eq!(theirs(&fight), 0);
    }
    fight.look(YOU, Vec3::new(0.0, 3.0, -8.0));
    fight.people[0].intent.tool = Tool::Item(Item::Gnomes);
    let before = fight.log.len();
    for _ in 0..3 {
        fight.fire(YOU, 0.6);
        fight.run(1.1);
    }
    let thrown = |one: &&(f32, Item, _)| one.1 == Item::Gnomes;
    assert!(fight.log[before..].iter().filter(thrown).count() >= 3);
    assert_eq!(fight.tools.price(YOU, Item::Plane), 0);
    assert_eq!(fight.tools.earned(YOU), earned);
}
