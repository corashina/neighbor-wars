//! When each hint is wanted and when it has done its job.

use wars_levels::Topic;
use wars_sim::Vector;
use wars_tools::Item;

use crate::facts::{Deed, Facts};
use crate::{Lesson, Lessons};

/// The player has turned and walked enough to know how.
const TURNED: f32 = 0.4;
const WALKED: f32 = 1.5;

/// The first of the teaching fights that has this card. Later fights show it too, as long as the player
/// doesn't know it. `None` waits until those fights are over.
fn first_in(lesson: Lesson) -> Option<Topic> {
    match lesson {
        Lesson::Planks | Lesson::Pile | Lesson::Prop | Lesson::Fix => Some(Topic::Repairing),
        Lesson::Block | Lesson::Ask => Some(Topic::Blocking),
        Lesson::Tools | Lesson::Combo => None,
        // The rest helps at once: how to play, what is dangerous, and tools in the player's hand.
        _ => Some(Topic::Dodging),
    }
}

/// Whether this card has to wait for a later fight, so that this one teaches only one thing. `topic`
/// is what the fight teaches, if it is one of the first three.
pub fn is_for_later(lesson: Lesson, topic: Option<Topic>) -> bool {
    topic.is_some_and(|now| first_in(lesson).is_none_or(|first| first > now))
}

/// Whether this card is what the fight is about. It goes first, and does not wait for less important
/// ones.
pub fn is_the_point(lesson: Lesson, topic: Option<Topic>) -> bool {
    topic.is_some() && first_in(lesson) == topic
}

/// The key that a card names, as its number among the keys for tools.
pub fn key(lesson: Lesson, facts: &Facts) -> usize {
    let key = match lesson {
        Lesson::Block => facts.trampoline_key,
        _ => facts.plane_key,
    };
    key.unwrap_or(0)
}

/// A card goes up now if the player doesn't know this yet.
pub fn is_wanted(lesson: Lesson, facts: &Facts, lessons: &Lessons) -> bool {
    // The first throw comes before everything that can wait.
    let can_throw = lessons.knows(Lesson::Throw);
    match lesson {
        Lesson::Dodge => facts.in_danger,
        Lesson::Stuck => facts.stuck,
        Lesson::Prop => facts.cracking.is_some(),
        // Walking goes first. Whoever throws from where they stand still hears about the rest.
        Lesson::Walk | Lesson::Throw => true,
        Lesson::Damage => can_throw,
        Lesson::Sidestep => lessons.knows(Lesson::Damage),
        Lesson::Fix => can_throw && facts.catapult_broken,
        Lesson::Planks => can_throw && facts.hole.is_some() && facts.planks > 0,
        Lesson::Pile => facts.just(Deed::LackedPlanks),
        Lesson::Parcel => facts.parcel.is_some(),
        Lesson::TheirParcel => facts.their_parcel.is_some(),
        Lesson::Load => {
            let empty = facts.loaded == 0 && facts.stone.is_some();
            lessons.knows(Lesson::Damage)
                && facts.has_catapult
                && !facts.catapult_broken
                && (empty || facts.stones > 0)
        }
        // The second large tool can wait until the first one has been used.
        Lesson::Phone => {
            // Without a catapult there is no first one.
            (lessons.knows(Lesson::Load) || lessons.knows(Lesson::Damage) && !facts.has_catapult)
                && facts.plane_key.is_some()
                && facts.coins >= facts.plane_price
                && !facts.plane
        }
        Lesson::Ask => can_throw && facts.family_key.is_some(),
        // One tool has a card of its own.
        Lesson::Tools => lessons.knows(Lesson::Damage) && facts.tools > 1,
        Lesson::Block => can_throw && facts.trampoline_key.is_some(),
        // Nobody can picture one before they have seen it.
        Lesson::Combo => facts.just(Deed::Combo),
        // These wait until somebody wants to know.
        Lesson::Catch => facts.chosen == Some(Item::ButterflyNet),
        Lesson::Pull => facts.chosen == Some(Item::Rug),
        Lesson::Cook => facts.chosen == Some(Item::Barbecue),
        Lesson::Party => facts.chosen == Some(Item::PartySpeaker),
    }
}

/// The player has done what the card asks for.
pub fn is_done(lesson: Lesson, facts: &Facts) -> bool {
    match lesson {
        Lesson::Dodge => !facts.in_danger,
        Lesson::Stuck => facts.just(Deed::WentHome),
        Lesson::Prop => facts.just(Deed::Propped),
        Lesson::Walk => facts.turned > TURNED && facts.walked > WALKED,
        Lesson::Throw => facts.just(Deed::HitHouse),
        Lesson::Fix => facts.just(Deed::Fixed),
        Lesson::Planks => facts.just(Deed::Nailed),
        Lesson::Pile => facts.just(Deed::TookPlanks),
        Lesson::Parcel => facts.just(Deed::OpenedParcel),
        Lesson::TheirParcel => facts.just(Deed::SmashedParcel),
        Lesson::Load => facts.just(Deed::Loaded),
        Lesson::Sidestep => facts.just(Deed::SteppedAside),
        Lesson::Block => facts.just(Deed::Blocked),
        Lesson::Phone => facts.just(Deed::Called),
        Lesson::Ask => facts.just(Deed::AskedFamily),
        Lesson::Tools => facts.just(Deed::OpenedTools),
        // News is not done but read.
        Lesson::Damage
        | Lesson::Catch
        | Lesson::Pull
        | Lesson::Combo
        | Lesson::Cook
        | Lesson::Party => false,
    }
}

/// The player can do this without being told, and then no card is needed.
pub fn needs_no_card(lesson: Lesson, facts: &Facts) -> bool {
    // Nobody shows that they can step aside by never being in danger.
    lesson != Lesson::Dodge && is_done(lesson, facts)
}

/// A card that is up may stay.
pub fn still_wanted(lesson: Lesson, facts: &Facts) -> bool {
    match lesson {
        Lesson::Stuck => facts.stuck,
        Lesson::Prop => facts.cracking.is_some(),
        Lesson::Fix => facts.catapult_broken,
        Lesson::Planks => facts.hole.is_some() && facts.planks > 0,
        Lesson::Load => !facts.catapult_broken && (facts.stones > 0 || facts.stone.is_some()),
        Lesson::Phone => facts.coins >= facts.plane_price,
        Lesson::Parcel => facts.parcel.is_some(),
        Lesson::TheirParcel => facts.their_parcel.is_some(),
        _ => true,
    }
}

/// A more urgent card takes the place of a less urgent one.
pub fn urgency(lesson: Lesson) -> u8 {
    match lesson {
        Lesson::Dodge => 4,
        Lesson::Stuck => 3,
        // A parcel comes only once, so it goes before what the fight teaches.
        Lesson::Prop | Lesson::Parcel | Lesson::TheirParcel => 2,
        Lesson::Pile => 1,
        _ => 0,
    }
}

/// Whether the player can do well without this for now. Such a card makes room for others after a
/// while and comes back later. A parcel comes only once, so its card stays until the parcel is gone.
pub fn can_wait(lesson: Lesson) -> bool {
    matches!(
        lesson,
        Lesson::Walk
            | Lesson::Fix
            | Lesson::Planks
            | Lesson::Pile
            | Lesson::Load
            | Lesson::Sidestep
            | Lesson::Block
            | Lesson::Phone
            | Lesson::Ask
            | Lesson::Tools
    )
}

/// Where the arrow of a card points, if it has one.
pub fn goal(lesson: Lesson, facts: &Facts) -> Option<Vector> {
    match lesson {
        Lesson::Throw | Lesson::Phone | Lesson::Ask => Some(facts.their_house),
        // First to a stone, and then with it to the catapult.
        Lesson::Load if facts.stones == 0 => facts.stone,
        Lesson::Load | Lesson::Fix => Some(facts.catapult),
        Lesson::Pile => Some(facts.pile),
        Lesson::Parcel => facts.parcel,
        Lesson::TheirParcel => facts.their_parcel,
        Lesson::Planks => facts.hole,
        Lesson::Prop => facts.cracking,
        // An arrow would point at the danger, and people run where arrows point.
        Lesson::Dodge
        | Lesson::Stuck
        | Lesson::Walk
        | Lesson::Damage
        | Lesson::Sidestep
        | Lesson::Block
        | Lesson::Catch
        | Lesson::Pull
        | Lesson::Combo
        | Lesson::Cook
        | Lesson::Party
        | Lesson::Tools => None,
    }
}

#[cfg(test)]
mod tests {
    use wars_sim::Sim;

    use super::*;

    #[test]
    fn a_stuck_player_hears_of_the_way_out_before_anything_else() {
        let campaign = wars_levels::campaign().expect("the levels load");
        let mut facts = Facts::new(&Sim::new(campaign.pair(0), &campaign.rules));
        let lessons = Lessons::default();
        assert!(!is_wanted(Lesson::Stuck, &facts, &lessons));
        facts.stuck = true;
        let first = Lesson::ALL
            .into_iter()
            .find(|lesson| is_wanted(*lesson, &facts, &lessons));
        assert_eq!(first, Some(Lesson::Stuck));
        assert!(urgency(Lesson::Stuck) > urgency(Lesson::Prop));
    }

    #[test]
    fn a_teaching_fight_keeps_the_cards_of_later_fights_away() {
        let waits = |lesson, topic| is_for_later(lesson, Some(topic));
        assert!(!waits(Lesson::Sidestep, Topic::Dodging));
        assert!(waits(Lesson::Planks, Topic::Dodging));
        assert!(!waits(Lesson::Planks, Topic::Repairing));
        assert!(waits(Lesson::Block, Topic::Repairing));
        assert!(!waits(Lesson::Planks, Topic::Blocking), "nobody misses it");
        assert!(waits(Lesson::Tools, Topic::Blocking));
        assert!(is_the_point(Lesson::Block, Some(Topic::Blocking)));
        assert!(!is_the_point(Lesson::Sidestep, Some(Topic::Blocking)));
        let all = Lesson::ALL.into_iter();
        assert_eq!(all.filter(|one| is_for_later(*one, None)).count(), 0);
    }

    #[test]
    fn the_card_about_a_parcel_does_not_wait_for_the_first_lessons() {
        let campaign = wars_levels::campaign().expect("the levels load");
        let mut facts = Facts::new(&Sim::new(campaign.pair(0), &campaign.rules));
        facts.parcel = Some(Vector::ZERO);
        let mut wanted = Lesson::ALL.into_iter();
        let first = wanted.find(|lesson| is_wanted(*lesson, &facts, &Lessons::default()));
        assert_eq!(first, Some(Lesson::Parcel));
        assert!(urgency(Lesson::Parcel) > urgency(Lesson::Walk));
    }
}
