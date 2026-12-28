//! The ten neighbours, from easy to hard. Tune the fights here.
//!
//! Each has a favourite tool and a weak point that a player can find out and use. Section 7 of
//! `docs/plan.md` has the list. `examples/duel.rs` measures how hard each one is.

use wars_tools::Special;

use crate::Character;

type Who = fn() -> Character;

/// Seconds of warning before the special move: of the first four, whom a new player meets, and of the
/// others.
const EARLY: f32 = 6.0;
const LATE: f32 = 3.0;

/// The people by the id of their house, in the order in which they are fought.
const PEOPLE: [(&str, Who); 10] = [
    ("garden_shed", Character::homeowner),
    ("holiday_cabin", Character::camper),
    ("brick_cottage", Character::pensioner),
    ("bungalow", Character::dog_owner),
    ("beach_house", Character::surfer),
    ("garden_villa", Character::gardener),
    ("town_house", Character::tv_fan),
    ("farmhouse", Character::farmer),
    ("glass_villa", Character::millionaire),
    ("grand_mansion", Character::pest_controller),
];

impl Character {
    /// Who lives in a house. An unknown house belongs to the pensioner.
    #[must_use]
    pub fn of(house: &str) -> Self {
        let found = PEOPLE.iter().find(|one| one.0 == house);
        found.map_or_else(Self::pensioner, |one| one.1())
    }

    /// 1. Throws whatever is at hand. Weak point: never repairs. The first fight teaches the player
    ///    to throw and to step aside, so many rocks go for the player, and each one is easy to see.
    #[must_use]
    pub fn homeowner() -> Self {
        Self {
            walk: 1.5,
            run: 3.0,
            rest: (4.8, 3.4),
            spread: 2.6,
            learning: 0.6,
            shows_rocks: Some(0.9),
            likes_rocks: 0.8,
            likes: &[("gnomes", 0.8), ("trampoline", 0.5)],
            cunning: 0.15,
            spite: 0.05,
            smashes: (0.3, 1.5),
            player_pause: 8.0,
            repair_pause: None,
            timing: (0.1, 0.25),
            alertness: 0.5,
            reaction: 0.6,
            special: Some((Special::Gnomes, EARLY)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 2. Weak point: takes very long to step aside. The wooden walls help too. This fight teaches the
    ///    player to close holes, so the slingshot goes for the ground floor.
    #[must_use]
    pub fn camper() -> Self {
        Self {
            walk: 1.3,
            run: 1.9,
            rest: (2.4, 1.4),
            spread: 2.6,
            learning: 0.65,
            likes_rocks: 0.6,
            likes: &[
                ("slingshot", 0.95),
                ("paint_balloon", 0.6),
                ("butterfly_net", 0.5),
            ],
            cunning: 0.5,
            smashes: (0.4, 1.0),
            alertness: 0.7,
            reaction: 2.4,
            repair_pause: Some(18.0),
            special: Some((Special::Slingshot, EARLY)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 3. Weak point: watches the catapult after loading it, and never steps aside for that time. This
    ///    fight teaches the player to block, so three stones come down at one place before the next.
    #[must_use]
    pub fn pensioner() -> Self {
        Self {
            walk: 1.6,
            run: 3.2,
            rest: (1.4, 0.7),
            eases: 0.0,
            spread: 2.0,
            learning: 0.55,
            shows_rocks: None,

            likes_rocks: 0.5,
            likes: &[
                ("catapult", 0.9),
                ("plane", 0.7),
                ("mattress", 0.5),
                ("rug", 0.5),
            ],
            cunning: 0.3,
            spite: 0.15,
            smashes: (0.5, 1.0),
            player_pause: 12.0,
            call_pause: 45.0,
            repair_pause: Some(14.0),

            timing: (0.2, 0.3),
            alertness: 0.6,
            reaction: 0.45,
            hide: 3.5,
            gloat: 2.5,
            nerves: 2,
            stubborn: 5,
            machines_stare: 3,

            admires_machine: 4.0,
            breaks: None,
            forgets: 0.0,
            fetches: false,
            moods: None,
            special: Some((Special::Catapult, EARLY)),
        }
    }

    /// 4. Quick on their feet. Weak point: runs after everything that lands on the lawn, so a rock
    ///    into the grass calls them away from a machine.
    #[must_use]
    pub fn dog_owner() -> Self {
        Self {
            walk: 2.6,
            run: 4.6,
            rest: (1.0, 0.6),
            spread: 1.8,
            likes_rocks: 0.7,
            likes: &[
                ("dog", 0.95),
                ("tennis_machine", 0.85),
                ("remote_car", 0.6),
                ("catapult", 0.7),
                ("plane", 0.6),
            ],
            player_pause: 12.0,
            timing: (0.25, 0.3),
            alertness: 0.75,
            reaction: 0.35,
            fetches: true,
            learning: 0.5,
            cunning: 0.55,
            smashes: (0.6, 0.7),
            repair_pause: Some(10.0),
            call_pause: 35.0,
            special: Some((Special::Dogs, EARLY)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 5. Attacks in quick waves. Weak point: a nap on the lawn after each of them.
    #[must_use]
    pub fn surfer() -> Self {
        Self {
            walk: 2.0,
            run: 3.6,
            rest: (0.4, 0.25),
            eases: 1.0,
            spread: 1.2,
            learning: 0.5,
            likes_rocks: 0.6,
            likes: &[
                ("cannon", 0.95),
                ("hose", 0.8),
                ("catapult", 0.9),
                ("plane", 0.95),
                ("barbecue", 0.6),
            ],
            cunning: 0.6,
            smashes: (0.7, 0.4),
            timing: (0.25, 0.3),
            alertness: 0.85,
            reaction: 0.4,
            breaks: Some((9, 6.0)),
            call_pause: 20.0,
            repair_pause: Some(6.0),
            special: Some((Special::Cannon, LATE)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 6. Aims at the ground floor. Weak point: walks away from most repairs half-way.
    #[must_use]
    pub fn gardener() -> Self {
        Self {
            walk: 2.0,
            run: 3.6,
            rest: (0.8, 0.4),
            eases: 1.0,
            spread: 1.8,
            learning: 0.5,
            likes_rocks: 0.5,
            likes: &[
                ("water_truck", 0.75),
                ("gnomes", 0.75),
                ("lawnmower", 0.8),
                ("thundercloud", 0.8),
                ("catapult", 0.8),
                ("plane", 0.8),
                ("cardboard_house", 0.6),
            ],
            cunning: 0.5,
            smashes: (0.7, 0.4),
            call_pause: 25.0,
            timing: (0.25, 0.3),
            alertness: 0.75,
            reaction: 0.4,
            forgets: 0.7,
            special: Some((Special::Repairs, LATE)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 7. Hits exactly what they stare at. Weak point: always the same spot, also for the machines,
    ///    so planks, a mattress or a mirror at that place stop nearly everything.
    #[must_use]
    pub fn tv_fan() -> Self {
        Self {
            walk: 1.6,
            run: 3.4,
            rest: (2.6, 1.1),
            eases: 1.0,
            spread: 1.6,
            learning: 0.35,
            likes_rocks: 0.45,
            likes: &[
                ("laser", 0.95),
                ("pizza", 0.6),
                ("catapult", 0.8),
                ("plane", 0.75),
                ("party_speaker", 0.7),
            ],
            cunning: 0.45,
            smashes: (0.8, 0.3),
            call_pause: 95.0,
            timing: (0.3, 0.3),
            alertness: 0.7,
            reaction: 0.45,
            stubborn: 14,
            machines_stare: 8,
            special: Some((Special::Laser, LATE)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 8. Never tires and repairs well. Weak point: hides for long after a single hit.
    #[must_use]
    pub fn farmer() -> Self {
        Self {
            walk: 2.2,
            run: 3.8,
            rest: (1.8, 0.7),
            eases: 1.0,
            spread: 2.3,
            learning: 0.5,
            likes_rocks: 0.45,
            likes: &[
                ("moles", 0.95),
                ("goats", 0.85),
                ("lawnmower", 0.85),
                ("catapult", 0.8),
                ("hail", 0.75),
                ("rug", 0.5),
                ("barbecue", 0.5),
            ],
            cunning: 0.3,
            spite: 0.2,
            smashes: (0.8, 0.2),
            call_pause: 60.0,
            repair_pause: Some(20.0),
            timing: (0.35, 0.3),
            alertness: 0.7,
            reaction: 0.4,
            nerves: 1,
            hide: 8.0,
            special: Some((Special::Goats, LATE)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 9. Phones as soon as there are coins. Weak point: never throws a rock by hand, so without the
    ///    machines nothing earns coins. The house has glass walls too.
    #[must_use]
    pub fn millionaire() -> Self {
        Self {
            walk: 1.8,
            run: 3.6,
            rest: (1.1, 0.4),
            eases: 1.0,
            spread: 1.8,
            learning: 0.45,
            likes_rocks: 0.0,
            likes: &[
                ("crane", 0.95),
                ("storm", 1.0),
                ("catapult", 0.8),
                ("slingshot", 0.45),
                ("fireworks", 0.8),
                ("laser", 0.8),
                ("cardboard_house", 0.6),
            ],
            cunning: 0.65,
            spite: 0.2,
            call_pause: 40.0,
            repair_pause: Some(10.0),
            timing: (0.4, 0.3),
            alertness: 0.85,
            reaction: 0.3,
            special: Some((Special::Calls, LATE)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    /// 10. Uses everything. The weak point is one of the others', and it changes.
    #[must_use]
    pub fn pest_controller() -> Self {
        Self {
            walk: 2.4,
            run: 4.2,
            rest: (4.5, 2.0),
            eases: 1.0,
            spread: 2.0,
            learning: 0.45,
            likes_rocks: 0.6,
            likes: &[
                ("bees", 0.9),
                ("moles", 0.65),
                ("magnet", 0.65),
                ("cannon", 0.85),
                ("fireworks", 0.8),
                ("catapult", 0.85),
                ("cyclone", 0.9),
                ("butterfly_net", 0.5),
                ("party_speaker", 0.6),
            ],
            cunning: 0.45,
            spite: 0.25,
            smashes: (0.95, 0.0),
            player_pause: 8.0,
            call_pause: 130.0,
            repair_pause: Some(14.0),
            timing: (0.45, 0.3),
            alertness: 0.9,
            reaction: 0.3,
            moods: Some(40.0),
            special: Some((Special::Copy, LATE)),
            ..Self::pensioner()
        }
        .without_machine_love()
    }

    fn without_machine_love(self) -> Self {
        Self {
            admires_machine: 0.0,
            machines_stare: if self.machines_stare == Self::pensioner().machines_stare {
                1
            } else {
                self.machines_stare
            },
            ..self
        }
    }

    /// The same person with the weak point of another neighbour. There are [`MOODS`] of them.
    pub(crate) fn in_mood(&self, number: usize) -> Self {
        let mut who = self.clone();
        match number {
            0 => who.reaction = Self::camper().reaction,
            1 => who.admires_machine = Self::pensioner().admires_machine,
            2 => who.fetches = true,
            3 => who.breaks = Some((3, 7.0)),
            4 => who.forgets = Self::gardener().forgets,
            _ => (who.nerves, who.hide) = (1, 6.0),
        }
        who
    }
}

/// How many weak points [`Character::in_mood`] knows.
pub(crate) const MOODS: usize = 6;

#[cfg(test)]
mod tests {
    use wars_tools::Item;

    use super::*;

    #[test]
    fn everybody_lives_in_a_house_and_brings_what_they_like() {
        let campaign = wars_levels::campaign().expect("the levels load");
        assert!(
            campaign
                .houses
                .iter()
                .map(|h| h.id.as_str())
                .eq(PEOPLE.map(|p| p.0))
        );
        for one in &campaign.neighbours {
            let who = Character::of(&one.house);
            let like = |id: &str| who.likes.iter().find(|l| l.0 == id).map_or(0.0, |l| l.1);
            for id in &one.brings {
                assert!(like(id) > 0.0, "{} brings {id} and never uses it", one.who);
            }
            let best = who.likes.iter().map(|l| l.1).fold(0.0, f32::max);
            assert!(like(&one.favourite) >= best - 0.05, "{}", one.who);
            let ready = one.brings.iter().any(|id| Item::from_id(id).is_some());
            assert!(ready, "{} has nothing but rocks", one.who);
        }
    }
}
