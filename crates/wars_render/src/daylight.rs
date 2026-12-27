//! Keeps the light that [`wars_art::daylight`] works out up to date while houses break. It does a
//! little in each frame, and new light fades in.

use glam::{Mat3, Quat, Vec2, Vec3};
use wars_art::daylight::{Daylight, Region};
use wars_art::mesh::Mesh;
use wars_art::palette::Rgb;

use crate::dress::{Piece, PieceMaterial};
use crate::gl::Volume;

/// Work for a second of a fight, in cells that rays pass. At 60 frames that is less than a
/// millisecond in each, and half of it on a PC that is short of time. Longer frames do more, or the
/// light would be late.
const SECOND: f32 = 12_000_000.0;
const SLOW_SECOND: f32 = SECOND * 0.5;
/// The longest frame that counts, in seconds.
const LONG: f32 = 0.06;
/// The same while a fight loads.
const LOAD: usize = 1_500_000;
/// Triangles of a house that go into the copy in a second.
const TRIANGLES: f32 = 72_000.0;
/// Seconds from the first move of a piece to the first look, so that something has changed by then.
const WAIT: f32 = 0.25;
/// Seconds from one look by a [`LightHelper`] to the next, and on a PC that is short of time.
const PAUSE: f32 = 1.0;
const SLOW_PAUSE: f32 = 2.5;
/// Seconds in which new light fades in.
const FADE: f32 = 0.5;
/// Pieces that moved by less than this let no light through, in metres.
pub const MOVED: f32 = 0.12;
/// Rubble and shade reach so far around a house, in metres.
const AROUND: f32 = 2.5;
/// What the lawn throws back.
const LAWN: Rgb = Rgb::hex(0x669544);

/// The pieces of a house as rays see them.
pub struct Solid {
    /// Three corners for each triangle, around the middle of their piece.
    corners: Vec<Vec3>,
    /// Where each piece ends in the corners, and its colour.
    pieces: Vec<(usize, Vec3)>,
}

impl Solid {
    pub fn new(pieces: &[Piece]) -> Self {
        let mut corners = Vec::new();
        let ends = pieces.iter().map(|piece| {
            // Glass lets rays through.
            if piece.material != PieceMaterial::Glass {
                corners.extend(piece.vertices.iter().map(|v| Vec3::from(v.position)));
            }
            (corners.len(), color(piece.material))
        });
        let pieces = ends.collect();
        Self { corners, pieces }
    }

    /// Puts a piece into the copy of the plot. Returns how many triangles it has.
    fn put(&self, piece: usize, (at, turn): (Vec3, Quat), light: &mut Daylight) -> usize {
        let Some(&(end, color)) = self.pieces.get(piece) else {
            return 0;
        };
        let start = piece.checked_sub(1).map_or(0, |i| self.pieces[i].0);
        let turn = Mat3::from_quat(turn);
        for t in self.corners[start..end].chunks_exact(3) {
            light.build([0, 1, 2].map(|i| at + turn * t[i]), color);
        }
        (end - start) / 3
    }
}

/// What a piece throws back, inside and outside taken together.
fn color(material: PieceMaterial) -> Vec3 {
    match material {
        PieceMaterial::Wood => Vec3::new(0.50, 0.32, 0.18),
        PieceMaterial::Brick => Vec3::new(0.50, 0.28, 0.20),
        PieceMaterial::RoofTile => Vec3::new(0.40, 0.16, 0.12),
        _ => Vec3::splat(0.4),
    }
}

/// A house that rays can meet.
pub trait Stands {
    fn solid(&self) -> &Solid;
    /// Middle and turn of a piece on the plot.
    fn place(&self, piece: usize) -> (Vec3, Quat);
}

/// Follows the rays somewhere else, so that no picture waits for them. It has a [`LightMaker`] there.
/// Everything goes as plain numbers, which a browser can hand to a worker.
pub trait LightHelper {
    /// Starts with a new plot. Answers about an older one no longer count.
    fn set_up(&mut self, numbers: &[f32], cells: &[u16]);
    /// Asks for a look. The next question comes only after the answer.
    fn ask(&mut self, order: &[f32]);
    /// The answer, once it is there.
    fn answer(&mut self) -> Option<Vec<u8>>;
    /// False if no answers will come. The renderer then does the work itself.
    fn works(&self) -> bool;
}

/// Works for a [`LightHelper`]: a second copy of the plot, with the houses to put into it.
pub struct LightMaker {
    light: Daylight,
    houses: Vec<Solid>,
}

impl LightMaker {
    /// Takes what [`LightHelper::set_up`] got. None if it makes no sense.
    #[must_use]
    pub fn new(numbers: &[f32], cells: &[u16]) -> Option<Self> {
        let (plot, mut rest) = numbers.split_first_chunk::<8>()?;
        let mut houses = Vec::new();
        while let Some((&[pieces, corners], more)) = rest.split_first_chunk::<2>() {
            let (pieces, more) = more.split_at_checked(4 * pieces as usize)?;
            let (corners, more) = more.split_at_checked(3 * corners as usize)?;
            let piece = |p: &[f32]| (p[0] as usize, Vec3::from_slice(&p[1..]));
            houses.push(Solid {
                corners: corners.chunks_exact(3).map(Vec3::from_slice).collect(),
                pieces: pieces.chunks_exact(4).map(piece).collect(),
            });
            rest = more;
        }
        let light = Daylight::from_parts(*plot, cells)?;
        Some(Self { light, houses })
    }

    /// Answers what [`LightHelper::ask`] got.
    #[must_use]
    pub fn look(&mut self, order: &[f32]) -> Vec<u8> {
        let Some((&[a, b, c, d, e, f, house], places)) = order.split_first_chunk::<7>() else {
            return Vec::new();
        };
        let region = Region {
            low: Vec3::new(a, b, c).as_ivec3(),
            high: Vec3::new(d, e, f).as_ivec3(),
        };
        // Without a house it is a part of the garden.
        if house >= 0.0
            && let Some(solid) = self.houses.get(house as usize)
        {
            self.light.clear(region);
            for (piece, place) in places.chunks_exact(7).enumerate() {
                let (at, turn) = place.split_at(3);
                let place = (Vec3::from_slice(at), Quat::from_slice(turn));
                solid.put(piece, place, &mut self.light);
            }
        }
        self.light.look(region);
        while self.light.trace(usize::MAX >> 1) {}
        self.light.cut(region)
    }
}

/// The numbers for [`LightMaker::new`], and the cells.
fn set_up(light: &Daylight, houses: &[impl Stands]) -> (Vec<f32>, Vec<u16>) {
    let (plot, cells) = light.parts();
    let mut numbers = plot.to_vec();
    for Solid { corners, pieces } in houses.iter().map(Stands::solid) {
        numbers.extend([pieces.len() as f32, corners.len() as f32]);
        for (end, color) in pieces {
            numbers.push(*end as f32);
            numbers.extend(color.to_array());
        }
        numbers.extend(corners.iter().flat_map(Vec3::to_array));
    }
    (numbers, cells)
}

/// The numbers for [`LightMaker::look`].
fn order(region: Region, house: Option<(usize, &impl Stands)>) -> Vec<f32> {
    let mut order = Vec::new();
    for corner in [region.low, region.high] {
        order.extend(corner.as_vec3().to_array());
    }
    order.push(house.map_or(-1.0, |(number, _)| number as f32));
    if let Some((_, house)) = house {
        for piece in 0..house.solid().pieces.len() {
            let (at, turn) = house.place(piece);
            order.extend(at.to_array());
            order.extend(turn.to_array());
        }
    }
    order
}

#[derive(Default)]
enum Stage {
    /// Waits for the garden and both houses, and then for something to break.
    #[default]
    Rest,
    /// The next piece of the next house. While a fight loads, one build covers both.
    Build {
        house: usize,
        last: usize,
        piece: usize,
    },
    Trace,
    /// A helper does it, for this house or for the garden.
    Asked(Option<usize>),
    /// How far the new light has come, from 0 to 1.
    Fade(f32),
}

pub struct Days {
    light: Daylight,
    /// Around each house.
    regions: [Region; 2],
    /// The first look at both houses is done.
    begun: bool,
    planted: bool,
    /// Seconds until each house needs a new look.
    due: [Option<f32>; 2],
    /// The parts of the plot that still wait for their first look. The houses go first.
    unseen: Vec<Region>,
    region: Region,
    stage: Stage,
    /// Seconds until a helper may be asked about a house again.
    pause: f32,
    /// The light of the region before this look.
    before: Vec<u8>,
    between: Vec<u8>,
}

impl Days {
    /// `half` is half the size of the plot. Each house has its middle on z, its width and depth.
    pub fn new(half: Vec2, sun: Vec3, houses: [(f32, (f32, f32)); 2]) -> Self {
        let light = Daylight::new(half, sun, LAWN);
        let regions = houses.map(|(middle, (width, depth))| {
            let half = Vec3::new(width * 0.5 + AROUND, 0.0, depth * 0.5 + AROUND);
            let middle = Vec3::Z * middle;
            light.around(middle - half, middle + half + Vec3::Y * 100.0)
        });
        Self {
            region: light.everything(),
            light,
            regions,
            begun: false,
            planted: false,
            due: [None; 2],
            unseen: Vec::new(),
            stage: Stage::Rest,
            pause: 0.0,
            before: Vec::new(),
            between: Vec::new(),
        }
    }

    pub fn plant(&mut self, garden: &Mesh) {
        self.light.plant(garden);
        self.planted = true;
    }

    /// The first look is on the screen.
    pub fn ready(&self) -> bool {
        self.begun
    }

    /// The lowest corner on the plot, and what turns metres into a place in the texture. Until the
    /// first look is done, every place sees the whole sky.
    pub fn frame(&self) -> (Vec3, Vec3) {
        let (low, scale) = self.light.frame();
        (low, if self.begun { scale } else { Vec3::ZERO })
    }

    /// Call it when pieces of a house, by number, are no longer where the last look saw them.
    pub fn broke(&mut self, house: usize) {
        let _ = self.due[house].get_or_insert(WAIT);
    }

    /// Does the next part of the first look, which replaces the volume. Returns whether there was
    /// anything to do.
    ///
    /// # Errors
    /// If the graphics card is out of memory.
    pub fn load(
        &mut self,
        gl: &glow::Context,
        volume: &mut Volume,
        houses: &[impl Stands],
        helper: &mut Option<Box<dyn LightHelper>>,
    ) -> Result<bool, String> {
        if self.begun || !self.planted || houses.len() < 2 {
            return Ok(false);
        }
        match self.stage {
            Stage::Rest => {
                let all = self.light.everything();
                self.light.clear(all);
                let [yours, theirs] = self.regions;
                let garden = all.without(yours).into_iter();
                self.unseen = garden.flat_map(|part| part.without(theirs)).collect();
                self.region = theirs;
                self.stage = Stage::Build {
                    house: 0,
                    last: 1,
                    piece: 0,
                };
            }
            Stage::Build { .. } => self.build(houses, usize::MAX),
            _ if self.light.trace(LOAD) => {}
            _ if self.region == self.regions[1] => {
                self.region = self.regions[0];
                self.light.look(self.region);
            }
            _ => {
                let new = Volume::new(gl, self.light.blocks(), self.light.texels())?;
                std::mem::replace(volume, new).free(gl);
                if let Some(helper) = helper {
                    let (numbers, cells) = set_up(&self.light, houses);
                    helper.set_up(&numbers, &cells);
                }
                self.stage = Stage::Rest;
                self.begun = true;
            }
        }
        Ok(true)
    }

    /// Does the part of this frame, or asks the helper if there is one. `quick` is for a PC with time
    /// to spare.
    pub fn follow<H: Stands>(
        &mut self,
        gl: &glow::Context,
        volume: &Volume,
        houses: &[H],
        helper: &mut Option<Box<dyn LightHelper>>,
        dt: f32,
        quick: bool,
    ) {
        if !self.begun {
            return;
        }
        for due in self.due.iter_mut().flatten() {
            *due -= dt;
        }
        self.pause -= dt;
        let mut helper = helper.as_mut().filter(|helper| helper.works());
        let second = if quick { SECOND } else { SLOW_SECOND };
        match self.stage {
            Stage::Rest => {
                let ready = helper.is_none() || self.pause <= 0.0;
                let waits = |i: &usize| ready && self.due[*i].is_some_and(|due| due <= 0.0);
                // The one that waits longer goes first, so that both have their turn.
                let next = (0..houses.len())
                    .filter(waits)
                    .min_by(|a, b| self.due[*a].partial_cmp(&self.due[*b]).expect("no NaN"));
                if let Some(house) = next {
                    self.due[house] = None;
                    self.region = self.regions[house];
                    if let Some(helper) = &mut helper {
                        helper.ask(&order(self.region, Some((house, &houses[house]))));
                        self.stage = Stage::Asked(Some(house));
                        return;
                    }
                    self.light.clear(self.region);
                    self.stage = Stage::Build {
                        house,
                        last: house,
                        piece: 0,
                    };
                } else if let Some(part) = self.unseen.pop() {
                    self.region = part;
                    if let Some(helper) = &mut helper {
                        helper.ask(&order(part, None::<(usize, &H)>));
                        self.stage = Stage::Asked(None);
                    } else {
                        self.look();
                    }
                }
            }
            Stage::Asked(house) => {
                let Some(helper) = helper else {
                    // It broke down, so this copy has to do it after all.
                    match house {
                        Some(house) => self.due[house] = Some(0.0),
                        None => self.unseen.push(self.region),
                    }
                    self.stage = Stage::Rest;
                    return;
                };
                if let Some(texels) = helper.answer() {
                    self.before = self.light.cut(self.region);
                    self.light.paste(self.region, &texels);
                    self.stage = Stage::Fade(0.0);
                    if house.is_some() {
                        self.pause = FADE + if quick { PAUSE } else { SLOW_PAUSE };
                    }
                }
            }
            Stage::Build { .. } => self.build(houses, (TRIANGLES * dt.min(LONG)) as usize),
            Stage::Trace => {
                if !self.light.trace((second * dt.min(LONG)) as usize) {
                    self.stage = Stage::Fade(0.0);
                }
            }
            Stage::Fade(share) => {
                let share = (share + dt / FADE).min(1.0);
                let after = self.light.cut(self.region);
                let mix = |(a, b): (&u8, &u8)| {
                    (f32::from(*a) + (f32::from(*b) - f32::from(*a)) * share + 0.5) as u8
                };
                self.between.clear();
                self.between.extend(self.before.iter().zip(&after).map(mix));
                volume.write(gl, self.region, &self.between);
                self.stage = if share < 1.0 {
                    Stage::Fade(share)
                } else {
                    Stage::Rest
                };
            }
        }
    }

    /// Puts about so many triangles of the houses into the copy.
    fn build(&mut self, houses: &[impl Stands], mut triangles: usize) {
        let Stage::Build {
            mut house,
            last,
            mut piece,
        } = self.stage
        else {
            return;
        };
        while house <= last {
            let solid = houses[house].solid();
            while piece < solid.pieces.len() {
                if triangles == 0 {
                    self.stage = Stage::Build { house, last, piece };
                    return;
                }
                let done = solid.put(piece, houses[house].place(piece), &mut self.light);
                triangles = triangles.saturating_sub(done);
                piece += 1;
            }
            (house, piece) = (house + 1, 0);
        }
        self.look();
    }

    fn look(&mut self) {
        self.before = self.light.cut(self.region);
        self.light.look(self.region);
        self.stage = Stage::Trace;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Wall(Solid);

    impl Stands for Wall {
        fn solid(&self) -> &Solid {
            &self.0
        }

        fn place(&self, piece: usize) -> (Vec3, Quat) {
            let turn = Quat::from_rotation_y(0.4 * piece as f32);
            (Vec3::new(piece as f32 - 1.0, 1.0, -3.0), turn)
        }
    }

    #[test]
    fn a_helper_finds_the_same_light() {
        let corners = [Vec3::NEG_ONE, Vec3::ONE, Vec3::new(1.0, -1.0, 0.0)];
        let wall = || {
            Wall(Solid {
                corners: corners.repeat(3),
                pieces: vec![(3, Vec3::splat(0.5)), (9, Vec3::X)],
            })
        };
        let houses = [wall(), wall()];
        let sun = Vec3::new(0.0, 0.6, 0.8);
        let mut light = Daylight::new(Vec2::new(6.3, 8.1), sun, LAWN);
        let mut maker = {
            let (numbers, cells) = set_up(&light, &houses);
            LightMaker::new(&numbers, &cells).expect("it has all the numbers")
        };
        let region = light.around(Vec3::new(-4.0, 0.0, -6.0), Vec3::new(4.0, 9.0, 0.0));
        let empty = light.cut(region);
        let there = maker.look(&order(region, Some((1, &houses[1]))));

        light.clear(region);
        for piece in 0..2 {
            houses[1].0.put(piece, houses[1].place(piece), &mut light);
        }
        light.look(region);
        while light.trace(1000) {}
        assert!(light.cut(region) == there, "the light is not the same");
        assert!(there != empty, "the wall throws no shade");
        light.paste(region, &empty);
        assert!(light.cut(region) == empty, "it went to another place");
    }
}
