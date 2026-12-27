/// Shares of the full width and height to draw at, best first. The first has small shapes near the
/// player and the extras, the second only the extras, and the third neither. All others have simpler
/// surfaces too.
const SCALES: [f32; 8] = [1.0, 1.0, 1.0, 1.0, 0.85, 0.7, 0.6, 0.5];
/// The best one without either.
const PLAIN: usize = 2;
/// The first is not tried again once it was too much this often.
const TRIES: u32 = 2;
/// Frames are judged by their average over this many seconds.
const WINDOW: f64 = 0.5;
/// A little slower than 60 FPS, so normal unevenness does not count as slow.
const SLOW_FRAME: f64 = 1.0 / 55.0;
/// The same for 30 FPS.
const SLOW_CALM_FRAME: f64 = 1.0 / 27.0;
/// At 30 FPS, a picture this many seconds after the last one comes too soon. A screen shows whole
/// pictures only, so on one with 60 or 120 pictures a second this gives 30, and never less than 27.
const TOO_SOON: f64 = 0.026;
/// Half the pictures of a screen slower than this would be too few.
const FAST_SCREEN: f64 = 1.0 / 56.0;
/// Share of the frame time that lowering must save to be worth the blur.
const WORTHWHILE: f64 = 0.1;
/// Longer frames are a hidden tab or a pause, not slow drawing.
const LONGEST_FRAME: f64 = 0.25;
/// Seconds of smooth play before something better is tried again.
const FIRST_RETRY: f64 = 10.0;
/// The same for the first try on a PC that was slow the last time.
const KNOWN_RETRY: f64 = 40.0;
const LONGEST_RETRY: f64 = 160.0;
/// 60 FPS has to hold for this many seconds, or the try failed. A sharper picture shows it at once.
const PROOF: f64 = 10.0;
/// Seconds of smooth play before this is worth remembering.
const SETTLED: f64 = 5.0;
/// Seconds to leave the resolution alone after lowering it did not help.
const GIVE_UP: f64 = 60.0;
/// What tells a memory with 30 FPS from one without.
const CALM: u8 = 10;

/// Draws less when the PC cannot keep up with 60 FPS, and goes back when it can.
///
/// First the richest parts go, and then the picture gets less sharp. If even that is too slow, it
/// asks for a steady 30 FPS, which looks smoother than a rate that jumps. Then there is twice the
/// time for each picture, so that is a better one again.
///
/// If a lower resolution does not make frames faster, drawing was not the cause. It then returns to
/// the full picture instead of blurring it for nothing.
#[derive(Debug, Clone)]
pub struct AutoResolution {
    level: usize,
    /// Whether it draws 30 pictures a second and not 60.
    calm: bool,
    time: f64,
    frames: u32,
    /// The average frame before the first step down, while still looking for a fast enough level.
    slow_at_full: Option<f64>,
    smooth_for: f64,
    retry_after: f64,
    resting: f64,
    trying: Option<Try>,
    /// How often the first level was too much.
    too_much: u32,
    /// Seconds between two pictures of the screen, which is the best that a PC can do.
    screen: f64,
    ticks: u32,
    ticking: f64,
    remembered: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Try {
    BetterPicture,
    /// 60 FPS again, and for how many seconds it still has to hold.
    FullRate(f64),
}

impl Default for AutoResolution {
    fn default() -> Self {
        Self {
            level: 0,
            calm: false,
            time: 0.0,
            frames: 0,
            slow_at_full: None,
            smooth_for: 0.0,
            retry_after: FIRST_RETRY,
            resting: 0.0,
            trying: None,
            too_much: 0,
            screen: f64::INFINITY,
            ticks: 0,
            ticking: 0.0,
            remembered: 0,
        }
    }
}

impl AutoResolution {
    /// Starts with what [`Self::news`] said the last time on this PC.
    #[must_use]
    pub fn known(memory: u8) -> Self {
        let level = usize::from(memory % CALM);
        if level >= SCALES.len() || memory / CALM > 1 {
            return Self::default();
        }
        let calm = memory >= CALM;
        let slow = calm || level >= PLAIN;
        Self {
            level,
            calm,
            retry_after: if slow { KNOWN_RETRY } else { FIRST_RETRY },
            remembered: memory,
            ..Self::default()
        }
    }

    /// What to remember about this PC, once there is something new that lasts.
    pub fn news(&mut self) -> Option<u8> {
        let now = self.level as u8 + if self.calm { CALM } else { 0 };
        let lasts = self.smooth_for >= SETTLED && self.trying.is_none();
        if now == self.remembered || !lasts {
            return None;
        }
        self.remembered = now;
        Some(now)
    }

    /// The share of the full width and height to draw at now.
    #[must_use]
    pub fn scale(&self) -> f32 {
        SCALES[self.level]
    }

    /// Whether there is time for effects that only make the picture richer. They go before the
    /// picture gets less sharp.
    #[must_use]
    pub fn extras(&self) -> bool {
        self.level < PLAIN
    }

    /// Whether there is time for grass, leaves and small parts of the houses near the player. They
    /// go first.
    #[must_use]
    pub fn shapes(&self) -> bool {
        self.level == 0
    }

    /// Whether surfaces and shadows have to be simpler. That goes before the picture gets less sharp.
    #[must_use]
    pub fn simple(&self) -> bool {
        self.level > PLAIN
    }

    /// Whether it holds a steady 30 FPS.
    #[must_use]
    pub fn calm(&self) -> bool {
        self.calm
    }

    /// Lets the small shapes try again, because another fight may cost less.
    pub fn new_fight(&mut self) {
        self.too_much = 0;
    }

    fn best(&self) -> usize {
        usize::from(self.too_much >= TRIES)
    }

    /// How much time there is for work that no picture has to wait for, from 1 down to 0.
    #[must_use]
    pub fn spare(&self) -> f32 {
        1.0 - self.level as f32 / (SCALES.len() - 1) as f32
    }

    /// Call it whenever the screen wants a picture, with the seconds since it last did. That shows how
    /// fast the screen is.
    pub fn tick(&mut self, seconds: f64) {
        if !(0.0..LONGEST_FRAME).contains(&seconds) {
            return;
        }
        self.ticking += seconds;
        self.ticks += 1;
        if self.ticking >= WINDOW {
            self.screen = self.screen.min(self.ticking / f64::from(self.ticks));
            (self.ticking, self.ticks) = (0.0, 0);
        }
    }

    /// Whether to leave the last picture on the screen, so many seconds after it came.
    #[must_use]
    pub fn skips(&self, seconds: f64) -> bool {
        self.calm && seconds < TOO_SOON
    }

    /// The longest average frame that is still smooth.
    fn slow(&self) -> f64 {
        if self.calm {
            SLOW_CALM_FRAME
        } else if self.screen.is_finite() {
            // Nothing is faster than the screen.
            SLOW_FRAME.max(self.screen * 1.1)
        } else {
            SLOW_FRAME
        }
    }

    /// Adds the time since the last frame. `simulation` is the part of it that the
    /// simulation took. If that alone makes a frame slow, a smaller picture would not help.
    pub fn frame(&mut self, seconds: f64, simulation: f64) {
        if !(0.0..LONGEST_FRAME).contains(&seconds) || simulation > self.slow() {
            return;
        }
        self.time += seconds;
        self.frames += 1;
        if self.time >= WINDOW {
            let average = self.time / f64::from(self.frames);
            let window = self.time;
            self.time = 0.0;
            self.frames = 0;
            self.judge(average, window);
        }
    }

    fn judge(&mut self, average: f64, window: f64) {
        if self.resting > 0.0 {
            self.resting -= window;
            return;
        }
        if average > self.slow() {
            self.lower(average);
            return;
        }
        self.slow_at_full = None;
        self.trying = match self.trying {
            Some(Try::FullRate(left)) if left > window => Some(Try::FullRate(left - window)),
            Some(_) if self.retry_after == KNOWN_RETRY => {
                // It can do more than the last time, so find out soon how much.
                self.retry_after = FIRST_RETRY;
                None
            }
            _ => None,
        };
        self.smooth_for += window;
        if self.smooth_for < self.retry_after {
            return;
        }
        let best = if self.calm { PLAIN } else { self.best() };
        if self.level > best {
            self.level -= 1;
            self.trying = Some(Try::BetterPicture);
        } else if self.calm {
            self.calm = false;
            self.trying = Some(Try::FullRate(PROOF));
        } else {
            return;
        }
        self.smooth_for = 0.0;
    }

    fn lower(&mut self, average: f64) {
        self.smooth_for = 0.0;
        self.too_much += u32::from(self.level == 0);
        if let Some(failed) = self.trying.take() {
            // It was too much. Wait longer before the next try.
            match failed {
                Try::BetterPicture => self.level += 1,
                Try::FullRate(_) => self.calm = true,
            }
            self.retry_after = (self.retry_after * 2.0).min(LONGEST_RETRY);
            return;
        }
        let before = *self.slow_at_full.get_or_insert(average);
        if self.level + 1 < SCALES.len() {
            self.level += 1;
            return;
        }
        let helped = average <= before * (1.0 - WORTHWHILE);
        if !self.calm && self.screen <= FAST_SCREEN {
            self.calm = true;
            self.level = if helped { PLAIN } else { self.best() };
            self.slow_at_full = None;
        } else if !helped {
            self.level = self.best();
            self.slow_at_full = None;
            self.resting = GIVE_UP;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: f64 = 1.0 / 60.0;

    /// Plays on a PC whose drawing takes `gpu` seconds at full size and whose own work takes `cpu`,
    /// with a screen of 60 pictures a second. Returns how many pictures a second it saw.
    fn play(auto: &mut AutoResolution, seconds: f64, gpu: f64, cpu: f64) -> f64 {
        play_with(auto, seconds, |_| gpu, cpu)
    }

    fn play_with(
        auto: &mut AutoResolution,
        seconds: f64,
        gpu: impl Fn(&AutoResolution) -> f64,
        cpu: f64,
    ) -> f64 {
        let (mut time, mut last, mut frames) = (0.0, -SCREEN, 0);
        // The graphics card may be one picture behind.
        let mut drawn = 0.0_f64;
        while time < seconds {
            let mut tick = SCREEN;
            if !auto.skips(time - last) {
                let scale = f64::from(auto.scale());
                auto.frame(time - last, cpu);
                (last, frames) = (time, frames + 1);
                drawn = drawn.max(time) + gpu(auto) * scale * scale;
                tick = SCREEN.max(cpu).max(drawn - time - SCREEN);
            }
            auto.tick(tick);
            time += tick;
        }
        f64::from(frames) / time
    }

    /// A PC that has shown a menu, which costs nothing.
    fn opened() -> AutoResolution {
        let mut auto = AutoResolution::default();
        (0..60).for_each(|_| auto.tick(SCREEN));
        auto
    }

    #[test]
    fn slow_graphics_get_the_sharpest_picture_that_is_smooth() {
        let mut auto = opened();
        play(&mut auto, 5.0, 0.030, 0.004);
        // 30 ms at full size is 21.7 ms at 0.85 and 14.7 ms at 0.7.
        assert_eq!(auto.scale(), 0.7);
        assert!(!auto.calm());
    }

    #[test]
    fn what_a_pc_can_do_is_there_the_next_time() {
        let mut auto = opened();
        assert_eq!(auto.news(), None, "nothing is known yet");
        play(&mut auto, 9.0, 0.030, 0.004);
        let memory = auto.news().expect("it found a level");
        assert_eq!(auto.news(), None, "it says so once");
        let next = AutoResolution::known(memory);
        assert_eq!(next.scale(), 0.7);
        assert!(!next.extras());

        // The last time something else kept the PC busy.
        let mut quick = AutoResolution::known(CALM + 7);
        play(&mut quick, 125.0, 0.005, 0.004);
        assert!(!quick.calm() && quick.shapes());

        for nonsense in [8, 9, 18, 20, 255] {
            assert!(AutoResolution::known(nonsense).shapes());
        }
    }

    #[test]
    fn a_pc_that_is_too_slow_for_60_gets_a_steady_30() {
        let mut auto = opened();
        // 80 ms at full size is 20 ms at the lowest level, and 28.8 ms at 0.6.
        play(&mut auto, 12.0, 0.080, 0.004);
        assert!(auto.calm());
        assert_eq!(auto.scale(), 0.6);
        let rate = play(&mut auto, 5.0, 0.080, 0.004);
        assert!((29.0..31.0).contains(&rate), "{rate}");
        // By now it may have tried a better picture once, and has to settle again.
        play(&mut auto, 6.0, 0.080, 0.004);
        let memory = auto.news().expect("it found a level");
        assert!(AutoResolution::known(memory).calm());
        // It becomes a faster PC, for example because it is plugged in.
        play(&mut auto, 300.0, 0.005, 0.004);
        assert!(!auto.calm() && auto.shapes());
    }

    #[test]
    fn slow_work_of_the_processor_does_not_blur_the_picture() {
        let mut auto = opened();
        play(&mut auto, 8.0, 0.005, 0.0183);
        assert_eq!(auto.scale(), 1.0);
        // 55 pictures a second for a moment every now and then are no reason to stay at 30.
        play(&mut auto, 40.0, 0.005, 0.004);
        assert!(!auto.calm());
    }

    #[test]
    fn a_screen_with_50_pictures_is_not_a_slow_pc() {
        let mut auto = AutoResolution::default();
        for _ in 0..500 {
            auto.tick(0.020);
            auto.frame(0.020, 0.004);
        }
        assert!(auto.shapes() && !auto.calm());
    }

    #[test]
    fn small_shapes_stay_away_once_they_were_too_much_twice() {
        let mut auto = opened();
        // Only the shapes are too much.
        let gpu = |auto: &AutoResolution| if auto.shapes() { 0.025 } else { 0.012 };
        for _ in 0..600 {
            play_with(&mut auto, 0.5, gpu, 0.004);
            assert!(auto.extras() && auto.scale() == 1.0);
        }
        assert!(auto.too_much == 2 && !auto.shapes());
        auto.new_fight();
        play(&mut auto, 200.0, 0.012, 0.004);
        assert!(auto.shapes());
    }

    #[test]
    fn steady_load_does_not_make_the_picture_flicker() {
        for gpu in [0.030, 0.080] {
            let mut auto = opened();
            let mut changes = 0;
            let mut last = (auto.scale(), auto.calm());
            for _ in 0..600 {
                play(&mut auto, 0.5, gpu, 0.004);
                let now = (auto.scale(), auto.calm());
                changes += u32::from(now != last);
                last = now;
            }
            assert!(changes <= 18, "{changes} changes in five minutes");
        }
    }
}
