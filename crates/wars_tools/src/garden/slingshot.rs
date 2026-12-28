//! The giant slingshot. It shoots flower pots full of pollen, or whatever heavy thing its owner has
//! picked up in the garden, such as the piano that the other side has just dropped there, or
//! something from the house that somebody has put into it.

use std::f32::consts::TAU;

use glam::Vec3;
use wars_core::Owner;

use super::{Pull, Wait, pass};
use crate::{
    Body, Cargo, Context, Gadget, Input, Item, Load, Model, Moment, Order, Part, Readiness,
    Refusal, STEP, Threat, aim::landing_of, intent::direction, over,
};

/// The band leaves at this height above the lawn, in metres.
pub(crate) const MUZZLE: f32 = 1.5;
/// Where the rubber starts: this far to each side, and this high, in metres.
const PRONG: (f32, f32) = (0.46, 1.55);
/// How far it turns to each side, and its lowest and highest aim, in radians.
const TURN: f32 = 1.2;
const PITCH: [f32; 2] = [-0.1, 1.0];
/// Speed without and with full power, in metres per second. Heavy things fly at a share of it.
pub(crate) const SPEED: [f32; 2] = [14.0, 26.0];
const HEAVY: f32 = 0.585;
/// Seconds to full power, and until the next shot.
const FILL: f32 = 0.6;
const LOAD: f32 = 45.0;
/// The shot leaves as soon as the button comes up, so the pull is the warning. Whoever the computer
/// plays pulls for this long, which gives the other side 2 seconds together with the flight.
pub(crate) const PULL: f32 = 1.5;
/// Steps between two looks at where a pulled shot would land.
const LOOK: u32 = 6;
/// The empty rubber swings this far past the fork after a shot, as a share of the pull. It swings
/// this often in a second, and calms down this fast.
const SWING: f32 = 0.6;
const SWINGS: f32 = 4.5;
const CALMS: f32 = 5.0;
/// Half the size of a flower pot, for working out where it lands, in metres.
const HALF: f32 = 0.2;
/// People pick up what is this close to them on the lawn, in metres.
const PICK_UP: f32 = 1.3;
/// Things lie there for this long, and at most this many.
const LIES: f32 = 45.0;
const MOST: usize = 3;

/// A heavy thing in the garden of the slingshot's owner.
#[derive(Clone, Copy, Debug)]
struct Litter {
    load: Load,
    at: Vec3,
    left: f32,
}

#[derive(Debug)]
pub(super) struct Slingshot {
    owner: Owner,
    pull: Pull,
    /// How far the band is pulled, from 0 to 1.
    power: f32,
    pitch: f32,
    /// Steps until the next look at where a pulled shot would land.
    look: u32,
    /// How far the band was pulled for the last shot, and the seconds since then.
    shot: (f32, f32),
    wait: Wait,
    carried: Option<Load>,
    litter: Vec<Litter>,
    danger: Option<Threat>,
}

impl Slingshot {
    pub fn new(owner: Owner) -> Self {
        Self {
            owner,
            pull: Pull::default(),
            power: 0.0,
            pitch: 0.3,
            look: 0,
            shot: (0.0, 0.0),
            wait: Wait::default(),
            carried: None,
            litter: Vec::new(),
            danger: None,
        }
    }

    /// What lies in the pouch. Things from a house go first.
    fn load(&self, body: &Body) -> Load {
        let thing = body.things.first().map(Load::Furniture);
        thing.or(self.carried).unwrap_or(Load::FlowerPot)
    }

    fn velocity(&self, body: &Body) -> Vec3 {
        let [slow, fast] = SPEED;
        let speed = (slow + (fast - slow) * self.power) * self.pace(body);
        direction(body.yaw, self.pitch) * speed
    }

    fn tidy(&mut self, input: &Input, cx: &mut Context) {
        self.litter.retain_mut(|one| {
            one.left -= STEP;
            !over(one.left)
        });
        if self.carried.is_some() || input.person.down {
            return;
        }
        let eye = input.person.eye.with_y(0.0);
        let near = |one: &Litter| one.at.distance(eye) < PICK_UP;
        if let Some(i) = self.litter.iter().position(near) {
            let one = self.litter.swap_remove(i);
            self.carried = Some(one.load);
            cx.happens(Item::Slingshot, Moment::Works, one.at);
        }
    }

    /// Where the pouch is. It goes back and down while the band is pulled, and swings after a shot.
    fn pouch(&self, body: &Body) -> Vec3 {
        let (pulled, since) = self.shot;
        let swing = libm::sinf(TAU * SWINGS * since) * libm::expf(-CALMS * since);
        let stretch = self.power - SWING * pulled * swing;
        let back = direction(body.yaw, self.pitch) * (0.2 + 1.1 * stretch);
        body.at + Vec3::Y * MUZZLE - back
    }

    /// Turns with whoever holds it, and shoots.
    fn work(&mut self, input: &Input, cx: &mut Context) {
        let Some(body) = cx.body.as_mut().filter(|body| !body.broken()) else {
            return;
        };
        if input.used {
            body.turn(input.person.intent.yaw, TURN);
            let [low, high] = PITCH;
            self.pitch = input.person.intent.pitch.clamp(low, high);
        }
        if !self.wait.over() {
            if input.pressed {
                cx.refuse(Refusal::Loading);
            }
            return;
        }
        let pulled = self.pull.power(FILL).is_some();
        if self.pull.release(input, true).is_some() {
            self.shoot(cx);
            return;
        }
        let Some(power) = self.pull.power(FILL) else {
            self.relax();
            return;
        };
        self.power = power;
        self.warn(cx);
        if !pulled {
            let at = cx.body.as_ref().map_or(Vec3::ZERO, |body| body.middle());
            cx.happens(Item::Slingshot, Moment::Warns, at);
        }
    }

    /// Nobody pulls any more, and nothing has left.
    fn relax(&mut self) {
        self.pull = Pull::default();
        self.power = 0.0;
        self.danger = None;
    }

    /// Tells both sides where the shot would land if it left now.
    fn warn(&mut self, cx: &mut Context) {
        let Some(body) = cx.body.as_deref() else {
            return;
        };
        self.look = self.look.saturating_sub(1);
        if self.danger.is_some() && self.look > 0 {
            return;
        }
        self.look = LOOK;
        let load = self.load(body);
        let muzzle = body.at + Vec3::Y * MUZZLE;
        let landing = landing_of(cx.world, muzzle, self.velocity(body), half(load));
        let id = self.danger.map(|danger| danger.id);
        self.danger = Some(Threat {
            id: id.unwrap_or_else(|| cx.new_id()),
            item: Item::Slingshot,
            at: landing.at,
            radius: load.reach(),
            left: FILL * (1.0 - self.power) + landing.seconds,
        });
    }

    fn shoot(&mut self, cx: &mut Context) {
        // A wall can have fallen since the last look, and the aim has moved.
        self.look = 0;
        self.warn(cx);
        let Some(body) = cx.body.as_mut() else {
            return;
        };
        let (load, velocity) = (self.load(body), self.velocity(body));
        let at = body.at + Vec3::Y * MUZZLE;
        if body.things.take_first().is_none() {
            self.carried = None;
        }
        if let Some(danger) = &mut self.danger {
            danger.left -= FILL * (1.0 - self.power);
        }
        cx.orders.push(Order::Launch {
            load,
            owner: cx.owner,
            at,
            velocity,
        });
        cx.happens(Item::Slingshot, Moment::Fires, at);
        self.shot = (self.power, 0.0);
        self.power = 0.0;
        self.wait.begin(LOAD * cx.tuning.wait);
    }
}

impl Gadget for Slingshot {
    fn step(&mut self, input: &Input, cx: &mut Context) {
        pass(&mut self.danger);
        self.wait.pass();
        self.shot.1 += STEP;
        self.tidy(input, cx);
        self.work(input, cx);
        // Its house draws furniture, so it must be in the pouch in every step.
        if let Some(body) = cx.body.as_deref()
            && let Some(thing) = body.things.first()
        {
            cx.orders.push(Order::Carry {
                object: thing.object,
                at: self.pouch(body),
                yaw: body.yaw,
            });
        }
    }

    fn landed(&mut self, load: Load, at: Vec3) {
        let fits = matches!(load, Load::Stone | Load::Piano | Load::Bathtub);
        if !fits || at.y > 0.6 || Owner::of_side(at.z) != self.owner {
            return;
        }
        let one = Litter {
            load,
            at: at.with_y(0.0),
            left: LIES,
        };
        // The same thing lands a few times while it bounces.
        let bounced = self
            .litter
            .iter_mut()
            .find(|old| old.load == load && LIES - old.left < 2.5 && old.at.distance(one.at) < 6.0);
        if let Some(old) = bounced {
            old.at = one.at;
            return;
        }
        if self.litter.len() == MOST {
            self.litter.remove(0);
        }
        self.litter.push(one);
    }

    fn broke(&mut self) {
        // What flies already goes on.
        if self.pull.power(FILL).is_some() {
            self.relax();
        }
    }

    fn at_rest(&self) -> bool {
        self.danger.is_none()
    }

    fn hurry(&mut self) {
        self.wait = Wait::default();
    }

    fn readiness(&self) -> Readiness {
        if self.wait.over() {
            Readiness::Ready
        } else {
            Readiness::Waiting(self.wait.share())
        }
    }

    fn power(&self) -> Option<f32> {
        self.pull.power(FILL)
    }

    fn pace(&self, body: &Body) -> f32 {
        if self.load(body) == Load::FlowerPot {
            1.0
        } else {
            HEAVY
        }
    }

    fn threats(&self, out: &mut Vec<Threat>) {
        out.extend(self.danger);
    }

    fn show(&self, body: Option<&Body>, out: &mut Vec<Part>) {
        for one in &self.litter {
            out.push(Part::new(model(one.load), one.at, one.at.x));
        }
        let Some(body) = body else { return };
        let mut fork = Part::new(Model::Slingshot, body.at, body.yaw);
        fork.roll = if body.broken() { 1.2 } else { 0.0 };
        out.push(fork);
        if body.broken() {
            return;
        }
        let at = self.pouch(body);
        let right = direction(body.yaw, 0.0).cross(Vec3::Y);
        let edge = right * HALF * 0.8;
        // The house draws its own furniture.
        if !self.wait.over() {
            // Nothing holds the rubber apart now.
            out.push(Part::between(Model::Band, at - edge, at + edge));
        } else if body.things.first().is_none() {
            let mut pouch = Part::new(model(self.load(body)), at, body.yaw);
            pouch.pitch = self.pitch;
            out.push(pouch);
        }
        for side in [-1.0, 1.0] {
            let prong = body.at + Vec3::Y * PRONG.1 + right * PRONG.0 * side;
            out.push(Part::between(Model::Band, prong, at + edge * side));
        }
    }
}

/// Half the size of what flies, for working out where it lands, in metres.
fn half(load: Load) -> f32 {
    match load {
        Load::Furniture(thing) => Cargo::Thing(thing).radius(),
        _ => HALF,
    }
}

fn model(load: Load) -> Model {
    match load {
        Load::Stone => Model::LyingStone,
        Load::Piano => Model::LyingPiano,
        Load::Bathtub => Model::LyingBathtub,
        _ => Model::FlowerPot,
    }
}
