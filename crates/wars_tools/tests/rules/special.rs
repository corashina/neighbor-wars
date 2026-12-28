//! The special move that a neighbour makes once in a fight.

use wars_tools::{
    Answer, Body, Event, Item, Load, STEP, Special, SpecialMoment, SpecialState, Tool, Vec3,
};

use crate::common::{Fight, THEM, YOU};

/// The neighbour stands in the garden in front of a house that is still whole.
fn fight(special: Special, warns: f32) -> Fight {
    let mut fight = Fight::at(0, &[]);
    fight.people[1].eye = Vec3::new(1.0, 1.6, -4.0);
    fight.tools.set_special(THEM, special, warns);
    fight
}

/// Runs and returns what happens to the move, with the seconds since the start of the fight.
fn watch(fight: &mut Fight, seconds: f32) -> Vec<(SpecialMoment, f32)> {
    let mut seen = Vec::new();
    for _ in 0..(seconds / STEP) as u32 {
        fight.run(STEP);
        seen.extend(fight.tools.events().iter().filter_map(|event| match event {
            Event::Special { moment, .. } => Some((*moment, fight.seconds)),
            _ => None,
        }));
    }
    seen
}

fn moments(fight: &mut Fight, seconds: f32) -> Vec<SpecialMoment> {
    let seen = watch(fight, seconds);
    seen.into_iter().map(|one| one.0).collect()
}

fn knock_over(fight: &mut Fight) {
    fight.sim.knock_over(THEM, Vec3::new(0.0, 1.0, -1.0));
}

#[test]
fn it_comes_once_when_35_percent_have_come_down() {
    let mut fight = fight(Special::Gnomes, 6.0);
    fight.tools.tell_damage([0.9, 0.34]);
    assert_eq!(moments(&mut fight, 1.0), [], "too early");
    fight.people[1].intent.act = true;
    fight.tools.tell_damage([0.0, 0.35]);
    fight.run(STEP);
    // Planks bring the house back, and it still comes.
    fight.tools.tell_damage([0.0, 0.2]);
    assert_eq!(moments(&mut fight, 1.0), [], "they are busy");
    assert!(fight.tools.special_waits(THEM));
    fight.people[1].intent.act = false;
    let seen = watch(&mut fight, 20.0);
    let [(first, begins), (then, starts), (last, _)] = seen[..] else {
        panic!("{seen:?}");
    };
    use SpecialMoment::{Ends, Starts, Warns};
    assert_eq!([first, then, last], [Warns, Starts, Ends]);
    assert!((starts - begins - 6.0).abs() < 0.05);
    fight.tools.tell_damage([0.0, 0.9]);
    assert_eq!(moments(&mut fight, 5.0), [], "never twice");
}

#[test]
fn a_hit_delays_the_warning_twice_and_then_stops_only_what_needs_hands() {
    use SpecialMoment::{Delayed, Starts, Stopped, Warns};
    let mut fight = fight(Special::Gnomes, 6.0);
    fight.tools.hasten_special(THEM);
    let up = |fight: &mut Fight| {
        while fight.sim.down(THEM) > 0.0 {
            fight.run(STEP);
        }
    };
    for _ in 0..2 {
        // For three seconds after a fall nothing knocks them over again.
        assert_eq!(moments(&mut fight, 3.5), [Warns]);
        knock_over(&mut fight);
        assert_eq!(moments(&mut fight, 1.0), [Delayed]);
        up(&mut fight);
    }
    assert_eq!(moments(&mut fight, 3.5), [Warns]);
    knock_over(&mut fight);
    fight.run(0.1);
    up(&mut fight);
    // The seconds on the ground did not count, and the warning did not begin again.
    assert_eq!(moments(&mut fight, 2.0), []);
    assert_eq!(moments(&mut fight, 1.5), [Starts]);
    let thrown = fight.launched;
    knock_over(&mut fight);
    assert_eq!(moments(&mut fight, 6.0), [Stopped]);
    assert!(fight.launched <= thrown + 1);
}

#[test]
fn every_move_does_something_and_costs_nothing() {
    for special in Special::ALL {
        let mut fight = Fight::at(0, &[Item::Catapult]);
        fight.people[1].eye = Vec3::new(1.0, 1.6, -4.0);
        fight.people[1].coins = 0;
        fight.tools.set_special(THEM, special, 3.0);
        fight.tools.hasten_special(THEM);
        let seen = moments(&mut fight, 45.0);
        use SpecialMoment::{Ends, Starts, Warns};
        assert_eq!(seen, [Warns, Starts, Ends], "{special:?}");
        assert!(fight.refused.is_empty(), "{special:?}");
        let machines = fight.tools.machines(YOU).count();
        let works = match special {
            // There is nothing to repair here.
            Special::Repairs => true,
            Special::Dogs => machines == 0 && !fight.tools.has_pile(YOU),
            _ => fight.sim.damage_share(YOU) > 0.0,
        };
        assert!(works, "{special:?} does something");
        assert_eq!(fight.tools.bodies().count(), 0, "{special:?} tidies up");
    }
}

#[test]
fn each_answer_stops_its_move() {
    for special in Special::ALL {
        let items = [Item::Pizza, Item::Mattress, Item::Mirror];
        let more = [Item::Hose, Item::Fireworks];
        let mut fight = Fight::at(0, &[&items[..], &more[..]].concat());
        fight.people[1].eye = Vec3::new(1.0, 1.6, -4.0);
        fight.tools.set_special(THEM, special, 3.0);
        fight.tools.hasten_special(THEM);
        assert_eq!(moments(&mut fight, 2.5), [SpecialMoment::Warns]);
        let answer = fight.tools.special(THEM).expect("it warns").answer();
        match answer {
            Answer::KnockOver => {
                assert_eq!(moments(&mut fight, 1.0), [SpecialMoment::Starts]);
                knock_over(&mut fight);
            }
            Answer::Hit => {
                let machine = fight.tools.second_catapult(THEM).expect("it comes");
                fight.tools.hit(Load::Piano, YOU, machine.middle());
            }
            Answer::Use(Item::Fireworks) => fight.tools.make_ready(YOU, Item::Fireworks),
            Answer::Use(shield @ (Item::Mattress | Item::Mirror)) => {
                let target = fight.tools.special(THEM).and_then(|one| one.target);
                let target = target.expect("it shows where it goes");
                let gun = |body: &&Body| matches!(body.item, Item::Cannon | Item::Laser);
                let gun = fight.tools.bodies().find(gun).expect("it stands there").at;
                fight.hold(YOU, shield);
                // It stands one metre ahead of whoever lets go of it.
                let way = target.lerp(gun, 0.4).with_y(1.6);
                fight.people[0].eye = way + Vec3::Z;
                fight.people[0].intent.yaw = 0.0;
                fight.people[0].intent.act = true;
            }
            Answer::Use(item) => {
                fight.people[0].intent.tool = Tool::Item(item);
                fight.run(STEP);
                fight.people[0].intent.fire = true;
            }
        }
        let seen = moments(&mut fight, 8.0);
        let last = seen.last();
        assert_eq!(last, Some(&SpecialMoment::Stopped), "{special:?} {seen:?}");
        assert_eq!(fight.tools.special(THEM), None);
    }
}

#[test]
fn nothing_goes_on_after_a_win() {
    let mut fight = fight(Special::Catapult, 3.0);
    fight.tools.hasten_special(THEM);
    fight.run(4.0);
    let state = fight.tools.special(THEM).map(|one| one.state);
    assert!(matches!(state, Some(SpecialState::Runs { .. })));
    fight.tools.triumph(YOU);
    assert_eq!(fight.tools.special(THEM), None);
    let before = fight.launched;
    fight.run(10.0);
    assert_eq!(fight.launched, before);
}
