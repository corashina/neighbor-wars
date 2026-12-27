//! Takes the pictures for the menus. The page asks for one after the other.
#![expect(unsafe_code, reason = "every WebGL call in glow is unsafe")]

use glow::{HasContext, PixelPackData};
use wars_art::garden::Between;
use wars_render::Studio;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext};

use crate::fight::Fight;
use crate::pictures::{self, Picture, Shows, Stage, View};
use crate::scenes;

/// Your house is the brick cottage in every fight.
const YOURS: usize = 2;
/// Size of the pictures that only let things get ready.
const SMALL: (u32, u32) = (16, 9);
/// Seconds between two of them.
const STEP: f32 = 0.02;

#[wasm_bindgen]
pub struct Photographer {
    context: WebGl2RenderingContext,
    canvas: HtmlCanvasElement,
    all: Vec<Picture>,
    /// The fight in front of the camera, the neighbour's house in it, and whether that has come down.
    fight: Option<(Fight, usize, bool, Option<Between>)>,
}

fn fail(e: impl std::fmt::Debug) -> JsError {
    JsError::new(&format!("{e:?}"))
}

#[wasm_bindgen]
impl Photographer {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement) -> Result<Photographer, JsError> {
        let campaign = wars_levels::campaign().map_err(fail)?;
        let houses: Vec<&str> = campaign.houses.iter().map(|h| h.id.as_str()).collect();
        let tools = campaign.stock.goods.iter().map(|good| good.id.as_str());
        let tools: Vec<&str> = std::iter::once("rocks").chain(tools).collect();
        Ok(Self {
            context: crate::web::context(&canvas)?,
            canvas,
            all: pictures::all(&houses, &tools),
            fight: None,
        })
    }

    /// Folder and name of each picture.
    pub fn names(&self) -> Vec<String> {
        self.all.iter().map(|one| one.name.clone()).collect()
    }

    /// Which of several browsers takes a picture. Each house is built by one of them.
    pub fn part(&self, number: usize, parts: usize) -> usize {
        let picture = &self.all[number];
        let turn = if picture.shows == Shows::Stage {
            number
        } else {
            picture.house
        };
        turn % parts
    }

    /// Width and height of a picture.
    pub fn size(&self, number: usize) -> Vec<u32> {
        let (width, height) = self.all[number].size;
        vec![width, height]
    }

    /// Draws a picture. Returns red, green, blue and clearness of each pixel, from the top left on.
    pub fn take(&mut self, number: usize) -> Result<Vec<u8>, JsError> {
        let picture = self.all[number].clone();
        let mut fight = self.set_up(&picture)?;
        let alone = picture.shows != Shows::All;
        let near = match picture.shows {
            Shows::Near(far) => Some(far),
            _ => None,
        };
        fight.studio(Studio {
            lens: Some(picture.view.lens),
            alone: None,
            near: None,
        });
        fight.stage = Some(picture.stage);
        // Glow would shine onto the empty ground.
        fight.rich = !alone;
        for _ in 0..25 {
            draw(&mut fight, picture.view, SMALL, STEP)?;
        }
        let (width, height) = picture.size;
        self.canvas.set_width(width);
        self.canvas.set_height(height);
        let gl = glow::Context::from_webgl2_context(self.context.clone());
        let mut on = |ground: Option<f32>, seconds| {
            fight.studio(Studio {
                lens: Some(picture.view.lens),
                alone: ground,
                near: ground.and(near),
            });
            draw(&mut fight, picture.view, picture.size, seconds)?;
            Ok::<_, JsError>(pixels(&gl, picture.size))
        };
        let pixels = if alone {
            // Between the two nothing may move.
            clear(on(Some(0.0), 1e-5)?, &on(Some(1.0), 1e-5)?)
        } else {
            // The first one of this size still sharpens what the second one shows.
            on(None, STEP)?;
            on(None, STEP)?
        };
        self.fight = Some((fight, picture.house, picture.ruin, picture.fence));
        Ok(pixels)
    }

    /// The fight for a picture, with everything in it ready.
    fn set_up(&mut self, picture: &Picture) -> Result<Fight, JsError> {
        let (mut fight, ruin) = match self.fight.take() {
            Some((fight, house, ruin, fence))
                if (house, fence) == (picture.house, picture.fence) && ruin <= picture.ruin =>
            {
                (fight, ruin)
            }
            _ => {
                let gl = glow::Context::from_webgl2_context(self.context.clone());
                let houses = [YOURS, picture.house];
                let mut fight = Fight::new(gl, houses, picture.fence).map_err(fail)?;
                fight.stage = Some(Stage::default());
                // Many tiles of the sky at once.
                fight.clouds = 20.0;
                for _ in 0..260 {
                    draw(&mut fight, picture.view, SMALL, STEP)?;
                }
                (fight, false)
            }
        };
        if picture.ruin && !ruin {
            fight.act("both");
            // Until the dust is gone.
            for _ in 0..330 {
                draw(&mut fight, picture.view, SMALL, 0.05)?;
            }
        }
        Ok(fight)
    }
}

fn draw(fight: &mut Fight, view: View, size: (u32, u32), seconds: f32) -> Result<(), JsError> {
    let way = view.at - view.eye;
    let look = (way.x.atan2(-way.z), way.y.atan2(way.with_y(0.0).length()));
    let scene = scenes::find("fight");
    fight
        .frame(seconds, size, &scene, view.eye, look)
        .map_err(fail)
}

/// What the canvas shows, with the top row first.
fn pixels(gl: &glow::Context, (width, height): (u32, u32)) -> Vec<u8> {
    let row = width as usize * 4;
    let mut upside_down = vec![0; row * height as usize];
    // SAFETY: the canvas has this size, and the buffer has four bytes for each of its pixels.
    unsafe {
        gl.read_pixels(
            0,
            0,
            width as i32,
            height as i32,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            PixelPackData::Slice(Some(&mut upside_down)),
        );
    }
    upside_down.chunks(row).rev().flatten().copied().collect()
}

/// Works out how clear each pixel is from the same picture on black and on white. Where nothing is,
/// the two differ the most.
fn clear(mut on_black: Vec<u8>, on_white: &[u8]) -> Vec<u8> {
    for (dark, light) in on_black.chunks_exact_mut(4).zip(on_white.chunks_exact(4)) {
        let through: i32 = (0..3)
            .map(|i| i32::from(light[i]) - i32::from(dark[i]))
            .sum();
        let solid = (255 - through / 3).clamp(0, 255);
        for channel in &mut dark[..3] {
            // Without the black that shines through.
            *channel = (i32::from(*channel) * 255 / solid.max(1)).min(255) as u8;
        }
        dark[3] = solid as u8;
    }
    on_black
}
