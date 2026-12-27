//! Counts the time of the special moves and does their work. What they are is in [`crate::special`].

use glam::Vec3;
use wars_core::{Owner, Who};

use super::{Slot, Tools, World};
use crate::{
    Answer, Body, Catapult, Event, Item, Job, JobKind, Load, Order, Person, Plane, Reach, STEP,
    Special, SpecialMoment, SpecialMove, SpecialState, Way,
    aim::aim,
    arms::{first_met, others},
    auto, over,
    special::{
        self, AGAIN, Act, BEFORE, BESIDE, COMES, DELAYS, FAST, FREE, HASTY, Plan, SEEN, SIGHT,
        Stage,
    },
};

/// How high above the lawn a gun has its barrel or its lens, in metres.
const GUN: f32 = 1.1;
/// The laser cuts this high, where a mirror can catch it, in metres.
const CUTS: f32 = 1.6;
/// The goats leave when they have broken so much, as a share of the house. A whole brick wall holds so
/// much up that the house would come down with it.
const ENOUGH: f32 = 0.06;
/// Metres between two packs of goats at the wall.
const PACKS: f32 = 1.3;
/// What is broken lies there for so many seconds before somebody drags it away.
const WRECK: f32 = 4.0;

/// What hurt the house of one side.
#[derive(Clone, Debug, Default)]
pub(super) struct Hurt {
    /// The tool that did so last.
    last: Option<Item>,
    /// The damage of each tool so far.
    all: Vec<(Item, f32)>,
}

impl Hurt {
    fn add(&mut self, more: f32) {
        let Some(item) = self.last.filter(|_| more > 0.0) else {
            return;
        };
        match self.all.iter_mut().find(|one| one.0 == item) {
            Some(one) => one.1 += more,
            None => self.all.push((item, more)),
        }
    }

    fn worst(&self) -> Option<Item> {
        let all = self.all.iter().copied();
        all.reduce(|a, b| if b.1 > a.1 { b } else { a })
            .map(|one| one.0)
    }
}

/// The tool that something comes from. Rocks count as gnomes, the closest thing to them.
fn source(load: Load) -> Item {
    match load {
        Load::Rock | Load::Gnome | Load::Shard | Load::Balloon => Item::Gnomes,
        Load::Stone | Load::Furniture(_) => Item::Catapult,
        Load::Piano | Load::Bathtub => Item::Plane,
        Load::Potato => Item::Cannon,
        Load::BowlingBall => Item::BowlingBall,
        Load::FlowerPot => Item::Slingshot,
        Load::FryingPan => Item::FryingPan,
        Load::Rocket => Item::Fireworks,
        Load::Mower => Item::Lawnmower,
        Load::TennisBall => Item::TennisMachine,
        Load::Hailstone => Item::Hail,
    }
}

/// Whether this breaks something of a house by itself. What flies reports its hits later.
fn breaks(order: &Order) -> bool {
    matches!(
        order,
        Order::Hit { .. }
            | Order::Strike { .. }
            | Order::Burn { .. }
            | Order::Undermine { .. }
            | Order::Bite { .. }
            | Order::Eat { .. }
            | Order::Soak { .. }
            | Order::Whirl { .. }
            | Order::Burst { .. }
    )
}

impl Tools {
    /// Gives this side a special move, before the fight begins. It warns for so many seconds. Nobody
    /// has one if nobody calls this.
    pub fn set_special(&mut self, owner: Owner, special: Special, warns: f32) {
        self.plans[owner.index()] = Some(Plan::new(special, warns));
    }

    /// The special move of this side, from the beginning of its warning until it is over.
    #[must_use]
    pub fn special(&self, owner: Owner) -> Option<SpecialMove> {
        self.plans[owner.index()].as_ref()?.seen(owner)
    }

    /// Whether the special move of this side could begin, but its owner is busy, lies on the ground or
    /// is behind the house.
    #[must_use]
    pub fn special_waits(&self, owner: Owner) -> bool {
        let plan = self.plans[owner.index()].as_ref();
        plan.is_some_and(|plan| plan.stage == Stage::Due)
    }

    /// Lets the special move come now, whatever the damage is. For tests, measurements and pictures.
    pub fn hasten_special(&mut self, owner: Owner) {
        if let Some(plan) = &mut self.plans[owner.index()]
            && plan.stage == Stage::Waits
        {
            plan.stage = Stage::Due;
        }
    }

    /// The catapult that somebody drags out for [`Special::Catapult`], for drawing.
    #[must_use]
    pub fn second_catapult(&self, owner: Owner) -> Option<Catapult> {
        let mut slots = self.slots.iter().filter(|slot| slot.owner == owner);
        slots.find_map(|slot| slot.gadget.catapult(slot.body.as_ref()?))
    }

    /// Everything that hits a house from now on is from this tool, until something else hits it.
    pub(super) fn blame(&mut self, owner: Owner, load: Load) {
        self.hurt[owner.other().index()].last = Some(source(load));
    }

    /// The same for what a tool has asked for since there were `before` orders.
    pub(super) fn blame_tool(&mut self, owner: Owner, item: Item, before: usize) {
        if self.orders[before..].iter().any(breaks) {
            self.hurt[owner.other().index()].last = Some(item);
        }
    }

    /// Remembers what did the damage since the last call.
    pub(super) fn learn(&mut self, damage: [f32; 2]) {
        for (i, hurt) in self.hurt.iter_mut().enumerate() {
            hurt.add(damage[i] - self.damage[i]);
        }
    }

    /// Whether repairs of this side go fast and need no planks. If so, this is how much faster.
    pub(super) fn repairs_fast(&self, who: Who) -> Option<f32> {
        let one = self.special(who.side())?;
        let runs = matches!(one.state, SpecialState::Runs { .. });
        (runs && who.is_main() && one.shows() == Special::Repairs).then_some(FAST)
    }

    /// Somebody who repairs that fast closes all holes at this place at once.
    pub(super) fn patch_beside(&mut self, owner: Owner, done: &Job) {
        let beside = |job: &Job| {
            let hole = job.kind == JobKind::Hole && job.owner == owner;
            hole && job != done && job.at.distance(done.at) < BESIDE
        };
        let holes = self.jobs.iter().filter(|job| beside(job));
        self.orders
            .extend(holes.map(|job| Order::Patch { owner, job: job.id }));
        self.jobs.retain(|job| !beside(job));
    }

    /// Lets the special moves come and go. Runs before the tools do their step.
    pub(super) fn step_specials(&mut self, crew: &[(Who, &Person)], world: &impl World) {
        for owner in Owner::BOTH {
            let person = crew[owner.index()].1;
            if let Some(mut plan) = self.plans[owner.index()].take() {
                self.go_on(owner, &mut plan, person, world);
                self.plans[owner.index()] = Some(plan);
            }
        }
        self.tidy_specials();
    }

    fn go_on(&mut self, owner: Owner, plan: &mut Plan, person: &Person, world: &impl World) {
        let answered = std::mem::take(&mut plan.answered);
        match plan.stage {
            Stage::Waits if self.damage[owner.index()] >= COMES => plan.stage = Stage::Due,
            Stage::Due if self.is_free(owner, person) => {
                self.warn(owner, plan, person, world);
            }
            Stage::Warns { .. } if answered || self.is_shielded(owner, plan) => {
                self.end(owner, plan, SpecialMoment::Stopped, person);
            }
            // After the last delay it only waits for them.
            Stage::Warns { .. } if person.down && plan.delays == DELAYS => {}
            Stage::Warns { .. } if person.down => {
                plan.delays += 1;
                plan.stage = Stage::Due;
                self.slots
                    .retain(|slot| slot.owner != owner || slot.act.is_none());
                self.tell_special(owner, plan, SpecialMoment::Delayed, person);
            }
            Stage::Warns { left } if over(left - STEP) => {
                let copies = plan.copies.and_then(Special::with);
                let shows = copies.unwrap_or(plan.special);
                plan.stage = Stage::Runs {
                    left: shows.lasts(),
                };
                plan.before = self.damage[owner.other().index()];
                self.begin(owner, shows, person, world);
                self.tell_special(owner, plan, SpecialMoment::Starts, person);
            }
            Stage::Warns { left } => plan.stage = Stage::Warns { left: left - STEP },
            Stage::Runs { left } => {
                let answer = plan.seen(owner).map(|one| one.answer());
                let falls = person.down && answer == Some(Answer::KnockOver);
                if answered || falls {
                    return self.end(owner, plan, SpecialMoment::Stopped, person);
                }
                let one = plan.seen(owner).map(|one| one.shows());
                let done = one != Some(Special::Repairs) && self.has_done(owner);
                let broke = self.damage[owner.other().index()] - plan.before;
                let fed = one == Some(Special::Goats) && broke > ENOUGH;
                if done || fed || over(left - STEP) {
                    return self.end(owner, plan, SpecialMoment::Ends, person);
                }
                plan.stage = Stage::Runs { left: left - STEP };
                self.use_tools(owner, plan, person, world);
            }
            Stage::Waits | Stage::Due | Stage::Over => {}
        }
    }

    fn tell_special(&mut self, owner: Owner, plan: &Plan, moment: SpecialMoment, person: &Person) {
        self.events.push(Event::Special {
            owner,
            special: plan.special,
            moment,
            at: person.feet(),
        });
    }

    /// Whether this person can begin a warning now: with free hands, and where the other side sees
    /// them.
    fn is_free(&self, owner: Owner, person: &Person) -> bool {
        let hands = &self.hands[owner.index()];
        let busy = hands.busy() || hands.holds.is_some() || hands.filled.is_some();
        let presses = person.intent.fire || person.intent.act;
        let [near, far] = SIGHT;
        let away = person.eye.z * owner.sign();
        !(busy || presses || person.down || self.triumph.is_some()) && (near..far).contains(&away)
    }

    /// Begins the warning, chooses what the move goes for and puts its tools on the lawn.
    fn warn(&mut self, owner: Owner, plan: &mut Plan, person: &Person, world: &impl World) {
        plan.stage = Stage::Warns { left: plan.warns };
        if plan.special == Special::Copy {
            plan.copies = self.hurt[owner.index()].worst().or(Some(Item::Gnomes));
        }
        let Some(one) = plan.seen(owner) else { return };
        let foe = owner.other();
        plan.target = None;
        for (item, act) in one.acts() {
            let place = (item.way() == Way::Machine).then(|| self.place_for(owner, item, person));
            let (at, dragged) = place.unwrap_or_default();
            let gun = at + Vec3::Y * GUN;
            let target = match item {
                Item::Cannon => {
                    let low = self.dice.place(world, foe, gun, Reach::Low);
                    low.map(|at| [at; 2])
                }
                Item::Laser => auto::ends(world, foe, CUTS),
                _ => None,
            };
            plan.target = target.map(|target| target[0]);
            // Nothing stands any more only if the fight is nearly over.
            let front = Vec3::new(0.0, CUTS, foe.sign() * 9.0);
            let target = target.unwrap_or([front, front + Vec3::X]);
            let Some(gadget) = special::tool(item, owner, at, target) else {
                continue;
            };
            let mut act = act;
            act.dragged = dragged.then_some((at, 0.0));
            let at = act.drag(owner, true).unwrap_or(at);
            self.slots.push(Slot {
                owner,
                item,
                tuning: FREE,
                gadget,
                body: place.map(|_| Body::new(item, owner, at, FREE)),
                pulled: None,
                used: None,
                act: Some(act),
            });
        }
        self.tell_special(owner, plan, SpecialMoment::Warns, person);
    }

    /// Where a machine of a special move stands, and whether somebody drags it there: to a place that
    /// no kit uses. So their own one goes on as usual, and it does not matter if that is broken.
    fn place_for(&self, owner: Owner, item: Item, person: &Person) -> (Vec3, bool) {
        if item == Item::Slingshot {
            let ahead = Vec3::Z * -owner.sign() * BEFORE;
            return ((person.feet() + ahead).with_y(0.0), false);
        }
        let [.., spare] = self.yards[owner.index()].machines;
        (spare, true)
    }

    /// Whether a shield of the other side is in the way of what comes, once everybody has seen the
    /// warning for a moment.
    fn is_shielded(&self, owner: Owner, plan: &Plan) -> bool {
        let (Stage::Warns { left }, Some(one)) = (plan.stage, plan.seen(owner)) else {
            return false;
        };
        let Answer::Use(shield) = one.answer() else {
            return false;
        };
        if shield.way() != Way::Shield || plan.warns - left < SEEN {
            return false;
        }
        let gun = self.slots.iter().find(|slot| slot.acts_for(owner));
        // Somebody may still drag it there.
        let gun = gun.and_then(|slot| match slot.act?.dragged {
            Some((home, _)) => Some(home),
            None => Some(slot.body?.at),
        });
        let (Some(gun), Some(target)) = (gun, plan.target) else {
            return false;
        };
        let solids: Vec<_> = self.solids().collect();
        let shields = others(owner, &solids);
        let from = gun + Vec3::Y * GUN;
        first_met(&shields, from, target).is_some_and(|(solid, _)| solid.item == shield)
    }

    /// The plane has no slot, so it begins here.
    fn begin(&mut self, owner: Owner, shows: Special, person: &Person, world: &impl World) {
        for slot in self.slots.iter_mut().filter(|slot| slot.acts_for(owner)) {
            if let Some(act) = &mut slot.act {
                act.goes = true;
            }
        }
        if shows != Special::Calls {
            return;
        }
        let roof = self
            .dice
            .place(world, owner.other(), person.eye, Reach::Above);
        let Some(mark) = roof else { return };
        let id = self.new_id();
        let load = [Load::Piano, Load::Bathtub][id as usize % 2];
        let plane = Plane::new(owner, load, id, person.eye, mark, world);
        self.events.push(Event::PlaneCalled {
            owner,
            at: plane.at,
        });
        self.extra_planes[owner.index()] = Some(plane);
    }

    /// Whether all tools of a move have done their work and nothing of them is under way.
    fn has_done(&self, owner: Owner) -> bool {
        let mut slots = self.slots.iter().filter(|slot| slot.acts_for(owner));
        let plane = self.extra_planes[owner.index()].is_some();
        !plane
            && slots.all(|slot| slot.act.is_some_and(|act| act.is_done()) && slot.gadget.at_rest())
    }

    /// Lets the tools of a move point at something and work.
    fn use_tools(&mut self, owner: Owner, plan: &mut Plan, person: &Person, world: &impl World) {
        let helpless = person.down || self.tied(owner);
        for i in 0..self.slots.len() {
            let slot = &mut self.slots[i];
            if !slot.acts_for(owner) {
                continue;
            }
            // Nobody whistles or phones on the ground or with paint in their eyes. Machines go on.
            let hands = slot.body.is_none() || slot.item == Item::Slingshot;
            let Some(act) = slot.act.as_mut().filter(|_| !(hands && helpless)) else {
                continue;
            };
            if !act.pass() {
                continue;
            }
            let (item, nth) = (slot.item, act.nth);
            if let Some(body) = slot.body.as_mut().filter(|_| !hands) {
                // It aims by itself.
                (body.on, body.loads) = (true, 1);
                act.press(item, Act::AHEAD);
                continue;
            }
            let weapon = special::weapon(item);
            let from = slot.body.map_or(person.eye, |body| body.at);
            let from = weapon.muzzle(from);
            let Some(target) = self.goal(owner, plan, (item, nth), from, world) else {
                continue;
            };
            let Some(aim) = aim(weapon, from, target) else {
                continue;
            };
            let slot = &mut self.slots[i];
            slot.gadget.hurry();
            if let Some(act) = &mut slot.act {
                act.press(item, aim);
            }
            plan.target = Some(target);
        }
    }

    /// What the tool of a move goes for next.
    fn goal(
        &mut self,
        owner: Owner,
        plan: &Plan,
        (item, nth): (Item, usize),
        from: Vec3,
        world: &impl World,
    ) -> Option<Vec3> {
        let foe = owner.other();
        match item {
            Item::Dog => {
                let there: Vec<_> = self.loot.iter().filter(|one| one.owner == foe).collect();
                there.get(nth % there.len().max(1)).map(|one| one.at)
            }
            Item::Goats => {
                let x = (nth as f32 - 1.0) * PACKS;
                let lawn = Vec3::new(x, 0.8, foe.sign());
                let wall = world.ray(lawn, lawn.with_z(foe.sign() * 13.0));
                wall.or_else(|| self.dice.place(world, foe, from, Reach::Low))
            }
            Item::Moles => self.dice.place(world, foe, from, Reach::Low),
            Item::Gnomes | Item::Slingshot => {
                // All gnomes go to the same corner of the house, and the shots go everywhere.
                let old = plan.target.filter(|_| item == Item::Gnomes);
                let at = old.or_else(|| self.dice.place(world, foe, from, Reach::Straight))?;
                let [aside, up] = match item {
                    Item::Slingshot => HASTY,
                    _ if old.is_some() => AGAIN,
                    _ => [0.0; 2],
                };
                let aside = aside * (self.dice.roll() * 2.0 - 1.0);
                Some(at + Vec3::new(aside, up * self.dice.roll(), 0.0))
            }
            _ => self.dice.place(world, foe, from, Reach::Straight),
        }
    }

    /// The move is over. What is in the air still flies, and animals and trucks still leave.
    fn end(&mut self, owner: Owner, plan: &mut Plan, moment: SpecialMoment, person: &Person) {
        self.tell_special(owner, plan, moment, person);
        self.close_special(owner, plan);
    }

    fn close_special(&mut self, owner: Owner, plan: &mut Plan) {
        plan.stage = Stage::Over;
        for slot in self.slots.iter_mut().filter(|slot| slot.owner == owner) {
            if let Some(act) = &mut slot.act {
                act.leave();
                // What it has begun must go on until it ends.
                act.goes = true;
                act.next = if slot.body.is_some_and(|body| body.broken()) {
                    WRECK
                } else {
                    0.0
                };
                slot.gadget.quit();
            }
        }
        // It flies away with its load.
        self.leaving.extend(self.extra_planes[owner.index()].take());
    }

    /// Nobody makes a special move any more, because somebody has won.
    pub(super) fn close_specials(&mut self) {
        for owner in Owner::BOTH {
            if let Some(mut plan) = self.plans[owner.index()].take() {
                if plan.stage != Stage::Over {
                    self.close_special(owner, &mut plan);
                }
                self.plans[owner.index()] = Some(plan);
            }
        }
    }

    /// Moves the machines of the moves to their places, and takes away what is not needed any more.
    pub(super) fn tidy_specials(&mut self) {
        let over_for = [0, 1].map(|i| {
            let plan = self.plans[i].as_ref();
            plan.is_none_or(|plan| plan.stage == Stage::Over)
        });
        self.slots.retain_mut(|slot| {
            let Some(act) = &mut slot.act else {
                return true;
            };
            let ends = over_for[slot.owner.index()];
            if ends {
                act.next -= STEP;
            }
            let leaves = ends && over(act.next) && slot.gadget.at_rest();
            let at = act.drag(slot.owner, !leaves);
            if let (Some(at), Some(body)) = (at, &mut slot.body) {
                body.at = at;
            }
            !leaves || act.dragged.is_some_and(|(_, share)| share > 0.0)
        });
    }

    /// The tool of a move has done its step, and asked for this since then. It costs nothing, and a
    /// refusal is no news for anybody.
    pub(super) fn finish_act(&mut self, index: usize, orders: usize, events: usize) {
        let mut n = 0;
        self.orders.retain(|order| {
            n += 1;
            n <= orders || !matches!(order, Order::Pay { .. })
        });
        let all = self.events.len();
        n = 0;
        self.events.retain(|event| {
            n += 1;
            n <= events || !matches!(event, Event::Refused { .. })
        });
        let slot = &mut self.slots[index];
        let (owner, item) = (slot.owner, slot.item);
        if self.events.len() < all
            && let Some(act) = &mut slot.act
        {
            act.again();
        }
        self.hear_tool(owner, item, events);
    }

    /// Looks at what happened in this step, or since then, for what stops a move.
    pub(super) fn hear_answers(&mut self) {
        for owner in Owner::BOTH {
            let Some(one) = self.special(owner) else {
                continue;
            };
            let answered = self.events.iter().any(|event| match event {
                Event::Used {
                    owner: who,
                    item,
                    moment,
                    ..
                } => *who == owner.other() && one.is_answered(*item, *moment),
                _ => false,
            });
            self.answer(owner, answered);
        }
    }

    /// A tool of a move of this side has just done its step.
    pub(super) fn hear_tool(&mut self, owner: Owner, tool: Item, before: usize) {
        let Some(one) = self.special(owner) else {
            return;
        };
        let beaten = self.events[before..].iter().any(|event| match event {
            Event::Used { item, moment, .. } => one.is_beaten(tool, *item, *moment),
            _ => false,
        });
        self.answer(owner, beaten);
    }

    /// `true` says that the move of this side is stopped. It ends in the next step.
    pub(super) fn answer(&mut self, owner: Owner, answered: bool) {
        if let Some(plan) = &mut self.plans[owner.index()] {
            plan.answered |= answered;
        }
    }

    /// A mattress of this side has stopped something.
    pub(super) fn hear_shield(&mut self, side: Owner, item: Item, load: Option<Load>) {
        let foe = side.other();
        let Some(one) = self.special(foe) else { return };
        let runs = matches!(one.state, SpecialState::Runs { .. });
        let potato = load == Some(Load::Potato) && item == Item::Mattress;
        self.answer(foe, runs && potato && one.answer() == Answer::Use(item));
    }
}

impl Slot {
    /// Whether it is here for a special move of this side, and not from the kit.
    fn acts_for(&self, owner: Owner) -> bool {
        self.act.is_some() && self.owner == owner
    }
}

/// How the tool of a special move is used in this step: by whom, whether at all, and whether the fire
/// button is down and went down.
pub(super) fn used(act: &Act, item: Item, person: &Person) -> (Person, [bool; 3]) {
    let (fire, pressed) = act.button();
    let used = act.goes && !person.down;
    (
        act.person(item, person),
        [used, used && fire, used && pressed],
    )
}
