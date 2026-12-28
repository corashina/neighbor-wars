//! What a person does for their special move. When it comes and what it sends is up to the tools, see
//! [`wars_tools::Tools::special`]. Here they only show it and play their part in it.

use wars_tools::{Intent, JobKind, Special, SpecialMove, SpecialState, Vec3, Weapon};

use crate::mind::Wish;
use crate::rival::Task;
use crate::{Doing, Rival, Scene};

/// So near to the fence and so far from it they are in plain sight, in metres. The tools allow a
/// little more, so that one step aside does not matter.
const SHOWS: [f32; 2] = [1.0, 6.5];

impl Rival {
    /// What they do now for their special move, or `None` if it leaves them free.
    pub(crate) fn special(&mut self, scene: &Scene) -> Option<Intent> {
        if self.helps() {
            return None;
        }
        if scene.tools.special_waits(self.owner) {
            return self.come_forward(scene);
        }
        let one = scene.tools.special(self.owner)?;
        let SpecialState::Runs { .. } = one.state else {
            self.forget_all();
            self.face_foe();
            self.set_doing(Doing::Warning);
            return Some(self.intent());
        };
        match one.shows() {
            Special::Gnomes => Some(self.throw(Weapon::Gnomes, &one)),
            Special::Slingshot => Some(self.throw(Weapon::Slingshot, &one)),
            Special::Repairs => Some(self.repair_all(scene)),
            // Machines, trucks and animals need nobody.
            _ => None,
        }
    }

    /// Ends what they do and goes where everybody sees them.
    fn come_forward(&mut self, scene: &Scene) -> Option<Intent> {
        if self.is_bound() {
            return None;
        }
        self.forget_all();
        let mut intent = self.intent();
        if scene.tools.holds(self.me).is_some() {
            intent.act = !self.acted;
            return Some(intent);
        }
        let away = self.at.z * self.owner.sign();
        let [near, far] = SHOWS;
        if (near..far).contains(&away) || self.go_to(self.start, true) {
            self.set_doing(Doing::Standing);
            self.face_foe();
        }
        Some(intent)
    }

    fn face_foe(&mut self) {
        let ahead = self.at - Vec3::Z * self.owner.sign();
        let foe = self.seen_foe.map(|seen| seen.0);
        self.turn_to(foe.unwrap_or(ahead));
    }

    /// The tools throw. Here is only how it looks.
    fn throw(&mut self, weapon: Weapon, one: &SpecialMove) -> Intent {
        if let Some(target) = one.target {
            self.turn_to(target);
        }
        self.set_doing(Doing::Using(weapon));
        self.intent()
    }

    /// Runs from one damage to the next.
    fn repair_all(&mut self, scene: &Scene) -> Intent {
        let mut intent = self.intent();
        let old = self.take_task().filter(|task| task.job.is_some());
        let task = old.or_else(|| {
            let kinds = [JobKind::Cracking, JobKind::Hole, JobKind::Machine];
            let (job, spot) = kinds
                .into_iter()
                .find_map(|kind| self.nearest_job(scene, kind))?;
            // For this wish they run.
            let mut task = Task::new(Wish::SaveRoom, spot, job.at, 0, self.time());
            task.job = Some(job);
            Some(task)
        });
        match task {
            Some(mut task) => {
                if self.carry_out(&mut task, scene, &mut intent) {
                    self.put_task(task);
                }
            }
            None => self.stand_ready(),
        }
        intent
    }
}
