//! `avif FROM TO` reads the raw pictures `folder/name.WIDTHxHEIGHT`, cuts off what is empty around
//! them, makes them smaller and writes `folder/name.avif`.

use std::{error::Error, fs, path::Path};

use ravif::{Encoder, Img, RGBA8};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// How the pictures of a folder are kept.
struct Rule {
    folder: &'static str,
    /// The largest width and height in pixels.
    most: [usize; 2],
    /// From 1 to 100.
    quality: f32,
    /// What is empty around the picture goes.
    cut: bool,
    /// From this share of the height down, something always lies over the picture. It is out of focus
    /// there, which saves a third of the file.
    soft: Option<f32>,
}

const RULES: [Rule; 6] = [
    Rule {
        folder: "scenes",
        most: [1600, 900],
        quality: 41.0,
        cut: false,
        soft: None,
    },
    Rule {
        folder: "houses",
        most: [1440, 810],
        quality: 40.0,
        cut: false,
        soft: Some(0.7),
    },
    Rule {
        folder: "ruins",
        most: [1024, 576],
        quality: 34.0,
        cut: false,
        soft: Some(0.7),
    },
    Rule {
        folder: "people",
        most: [400, 540],
        quality: 50.0,
        cut: true,
        soft: None,
    },
    Rule {
        folder: "tools",
        most: [288, 288],
        quality: 48.0,
        cut: true,
        soft: None,
    },
    Rule {
        folder: "wood",
        most: [1000, 300],
        quality: 50.0,
        cut: true,
        soft: None,
    },
];

/// Below this, nobody sees a pixel.
const CLEAR: u8 = 12;

struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<RGBA8>,
}

fn main() -> Result<()> {
    let mut paths = std::env::args_os().skip(1);
    let (Some(from), Some(to)) = (paths.next(), paths.next()) else {
        return Err("usage: avif FROM TO".into());
    };
    for rule in &RULES {
        let folder = Path::new(&from).join(rule.folder);
        // A picture can be drawn alone.
        let Ok(files) = fs::read_dir(folder) else {
            continue;
        };
        let to = Path::new(&to).join(rule.folder);
        fs::create_dir_all(&to)?;
        for file in files {
            let file = file?.path();
            let name = file.file_stem().ok_or("a file without a name")?;
            let mut picture = read(&file)?;
            if rule.cut {
                picture = cut(&picture)?;
            }
            let mut small = shrink(&picture, rule.most);
            if let Some(from) = rule.soft {
                soften(&mut small, from);
            }
            let made = Encoder::new()
                .with_quality(rule.quality)
                .with_alpha_quality(65.0)
                .with_speed(3)
                .encode_rgba(Img::new(&small.pixels, small.width, small.height))?;
            fs::write(to.join(name).with_extension("avif"), &made.avif_file)?;
        }
    }
    let mut all = 0;
    for rule in &RULES {
        let files = fs::read_dir(Path::new(&to).join(rule.folder))
            .into_iter()
            .flatten();
        let sizes = files.map(|file| Ok(file?.metadata()?.len()));
        let sizes: Vec<u64> = sizes.collect::<Result<_>>()?;
        let sum: u64 = sizes.iter().sum();
        println!(
            "{}: {} pictures, {} KB",
            rule.folder,
            sizes.len(),
            sum / 1024
        );
        all += sum;
    }
    println!("together: {} KB", all / 1024);
    Ok(())
}

fn read(file: &Path) -> Result<Picture> {
    let size = file.extension().and_then(|size| size.to_str());
    let (width, height) = size
        .and_then(|size| size.split_once('x'))
        .ok_or("no size")?;
    let (width, height) = (width.parse()?, height.parse()?);
    let bytes = fs::read(file)?;
    let pixels: Vec<RGBA8> = bytes
        .chunks_exact(4)
        .map(|p| RGBA8::new(p[0], p[1], p[2], p[3]))
        .collect();
    if pixels.len() != width * height {
        return Err(format!("{} has another size", file.display()).into());
    }
    Ok(Picture {
        width,
        height,
        pixels,
    })
}

fn cut(picture: &Picture) -> Result<Picture> {
    let Picture { width, height, .. } = *picture;
    let seen = |x: usize, y: usize| picture.pixels[y * width + x].a > CLEAR;
    let columns: Vec<usize> = (0..width)
        .filter(|x| (0..height).any(|y| seen(*x, y)))
        .collect();
    let rows: Vec<usize> = (0..height)
        .filter(|y| (0..width).any(|x| seen(x, *y)))
        .collect();
    let ends = |all: &[usize]| Some((*all.first()?, *all.last()?));
    let ((left, right), (top, bottom)) =
        ends(&columns).zip(ends(&rows)).ok_or("an empty picture")?;
    let pixels = (top..=bottom)
        .flat_map(|y| &picture.pixels[y * width + left..=y * width + right])
        .copied()
        .collect();
    Ok(Picture {
        width: right - left + 1,
        height: bottom - top + 1,
        pixels,
    })
}

/// Makes a picture fit. Each new pixel is the mean of all that it covers.
fn shrink(picture: &Picture, most: [usize; 2]) -> Picture {
    let fits = |from: usize, to: usize| from as f32 / to as f32;
    let step = fits(picture.width, most[0])
        .max(fits(picture.height, most[1]))
        .max(1.0);
    let size = |from: usize| ((from as f32 / step).round() as usize).max(1);
    let (width, height) = (size(picture.width), size(picture.height));
    // What a new pixel covers of the old ones along one side, and how much of each.
    let covers = |at: usize, new: usize, old: usize| {
        let step = old as f32 / new as f32;
        let (from, to) = (at as f32 * step, (at + 1) as f32 * step);
        let last = (to.ceil() as usize).min(old);
        (from as usize..last)
            .map(move |i| (i, (to.min(i as f32 + 1.0) - from.max(i as f32)).max(0.0)))
    };
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0.0; 4];
            let mut all = 0.0;
            for (from_y, tall) in covers(y, height, picture.height) {
                for (from_x, wide) in covers(x, width, picture.width) {
                    let pixel = picture.pixels[from_y * picture.width + from_x];
                    let share = tall * wide;
                    // A clear pixel has no colour of its own to add.
                    let solid = f32::from(pixel.a) * share;
                    for (sum, channel) in sum.iter_mut().zip([pixel.r, pixel.g, pixel.b]) {
                        *sum += f32::from(channel) * solid;
                    }
                    sum[3] += solid;
                    all += share;
                }
            }
            let solid = sum[3].max(1e-3);
            let [r, g, b] = [0, 1, 2].map(|i| (sum[i] / solid).round() as u8);
            pixels.push(RGBA8::new(r, g, b, (sum[3] / all).round() as u8));
        }
    }
    Picture {
        width,
        height,
        pixels,
    }
}

/// Blurs a picture from this share of its height on, more and more towards the bottom.
fn soften(picture: &mut Picture, from: f32) {
    let Picture { width, height, .. } = *picture;
    // The sum of all pixels above and to the left of each.
    let mut sums = vec![[0u32; 3]; (width + 1) * (height + 1)];
    let at = |x: usize, y: usize| y * (width + 1) + x;
    for y in 0..height {
        let mut row = [0; 3];
        for x in 0..width {
            let pixel = picture.pixels[y * width + x];
            for (i, channel) in [pixel.r, pixel.g, pixel.b].into_iter().enumerate() {
                row[i] += u32::from(channel);
                sums[at(x + 1, y + 1)][i] = sums[at(x + 1, y)][i] + row[i];
            }
        }
    }
    let first = (height as f32 * from) as usize;
    for y in first..height {
        let deep = (y - first) as f32 / (height - first) as f32;
        let reach = (deep * height as f32 / 40.0) as usize;
        let (top, bottom) = (y.saturating_sub(reach), (y + reach + 1).min(height));
        for x in 0..width {
            let (left, right) = (x.saturating_sub(reach), (x + reach + 1).min(width));
            let area = ((bottom - top) * (right - left)) as u32;
            let [r, g, b] = [0, 1, 2].map(|i| {
                let sum = sums[at(right, bottom)][i] + sums[at(left, top)][i]
                    - sums[at(left, bottom)][i]
                    - sums[at(right, top)][i];
                (sum / area) as u8
            });
            let pixel = &mut picture.pixels[y * width + x];
            *pixel = RGBA8::new(r, g, b, pixel.a);
        }
    }
}
