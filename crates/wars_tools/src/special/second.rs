//! The second catapult of [`Special::Catapult`](crate::Special::Catapult). It works like the usual
//! one, but brings its stones along and winds up much faster.

use wars_core::Owner;

use crate::{
    Body, Catapult, CatapultState, Context, Event, Gadget, Input, Item, Load, Order, Reach, Threat,
    Tuning, Vec3, aim::landing_of, catapult::Done, garden::pass,
};

/// Stones that it shoots.
pub(crate) const STONES: u32 = 4;
/// Seconds from one stone leaving until the next can be aimed.
const LOADS: f32 = 4.0;
/// Of a stone, in metres.
const RADIUS: f32 = 0.26;

#[derive(Debug)]
pub(crate) struct Second {
    machine: Catapult,
    danger: Option<Threat>,
}

impl Second {
    pub fn new(owner: Owner) -> Self {
        let mut machine = Catapult::new(owner, Vec3::ZERO, Tuning::default());
        (machine.loads, machine.load) = (STONES, LOADS);
        Self {
            machine,
            danger: None,
        }
    }

    fn shoot(&mut self, cx: &mut Context) {
        let machine = &mut self.machine;
        let (owner, from, velocity) = (machine.owner, machine.muzzle(), machine.velocity());
        machine.power = 0.0;
        cx.orders.push(Order::Launch {
            load: Load::Stone,
            owner,
            at: from,
            velocity,
        });
        let at = machine.middle();
        cx.events.push(Event::CatapultShot { owner, at });
        // A wall can have fallen since the wind-up.
        let landing = landing_of(cx.world, from, velocity, RADIUS);
        if let Some(danger) = &mut self.danger {
            (danger.at, danger.left) = (landing.at, landing.seconds);
        }
    }

    fn wind_up(&mut self, cx: &mut Context) {
        let machine = &mut self.machine;
        if !machine.aims() {
            // Half of the stones go for the walls.
            let above = cx.roll() < 0.5;
            let reach = if above { Reach::Above } else { Reach::Straight };
            let place = cx.target(machine.muzzle(), reach);
            if !place.is_some_and(|place| machine.aim_at(place)) {
                return;
            }
        }
        if !machine.turn() {
            return;
        }
        machine.loads -= 1;
        machine.state = CatapultState::WindingUp {
            left: Catapult::WIND_UP,
        };
        let landing = landing_of(cx.world, machine.muzzle(), machine.velocity(), RADIUS);
        self.danger = Some(Threat {
            id: cx.new_id(),
            item: Item::Catapult,
            at: landing.at,
            radius: Load::Stone.reach(),
            left: Catapult::WIND_UP + landing.seconds,
        });
        let (owner, at) = (machine.owner, machine.middle());
        cx.events.push(Event::WindUp { owner, at });
    }
}

impl Gadget for Second {
    fn step(&mut self, _input: &Input, cx: &mut Context) {
        pass(&mut self.danger);
        let Some(body) = cx.body.as_deref().filter(|body| !body.broken()) else {
            return;
        };
        self.machine.at = body.at;
        if let Some(Done::Shot) = self.machine.wait_on() {
            self.shoot(cx);
        }
        if self.machine.state == CatapultState::Ready && self.machine.loads > 0 {
            self.wind_up(cx);
        }
    }

    fn broke(&mut self) {
        if matches!(self.machine.state, CatapultState::WindingUp { .. }) {
            self.danger = None;
        }
        self.machine.breaks();
        self.machine.loads = 0;
    }

    fn quit(&mut self) {
        self.machine.loads = 0;
        if matches!(self.machine.state, CatapultState::WindingUp { .. }) {
            self.danger = None;
            self.machine.power = 0.0;
            self.machine.state = CatapultState::Ready;
        }
    }

    fn at_rest(&self) -> bool {
        let winds = matches!(self.machine.state, CatapultState::WindingUp { .. });
        self.machine.loads == 0 && !winds && self.danger.is_none()
    }

    fn threats(&self, out: &mut Vec<Threat>) {
        out.extend(self.danger);
    }

    fn catapult(&self, body: &Body) -> Option<Catapult> {
        let mut machine = self.machine;
        (machine.at, machine.health) = (body.at, body.health);
        Some(machine)
    }
}
