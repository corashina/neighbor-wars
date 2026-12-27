# Graphics quality and its cost

What makes the picture richer, what each part costs, and how to measure a new one. How the parts look and where they are: [Light and air](../crates/wars_art/ART_DIRECTION.md#light-and-air).

## Four levels

| Level | Who gets it | What it holds |
|---|---|---|
| Simple | PCs that are too slow for plain | Plain with hard shadow edges, and stains only on old outer walls and roofs |
| Plain | Most PCs | Everything in the one solid shader and the sky: colour, haze, traced daylight, contact shade, clouds, stars, wind, reflections |
| Rich | PCs that keep up | Plain, and god rays, window shafts, glow, a darker rim, finer detail, light on edges, deeper dark tones, dark corners, soft shadow edges, fine grain and sharper floors at a slant |
| Shapes | PCs with time to spare | Rich, and small shapes near the player: standing grass, loose leaves, parts of windows, doors and roofs, torn edges |

`AutoResolution` starts at shapes. When frames take too long, its first step leaves out the small shapes, its second the rich part, and its third goes down to simple. All three keep the full resolution. Only later steps make the picture less sharp. Shapes that were too much twice are not tried again before the next fight. There is no setting for it.

If even the least sharp picture misses 60 FPS, or if the processor is what is slow, the game draws a steady 30 pictures a second in a fight. A steady rate looks smoother than one that jumps between 30 and 60, and with twice the time for each picture it can be sharper again. The rules of the fight still run 60 times a second. Menus are not slowed down.

The browser keeps what the PC could do (`neighbor-wars.picture`), once it was smooth for 5 seconds. The next visit starts there instead of stuttering first. After 40 smooth seconds the game tries something better, and then again every 10 as long as that works.

## Cost

Milliseconds for one picture of 1280 x 720, drawn by the processor in Chromium (SwiftShader) on 2026-12-24. **These numbers only compare versions. They say nothing about the frame rate on a real graphics card**, which has not been measured yet.

| View | Before | Plain | Rich |
|---|---|---|---|
| Both houses from above | 216 | 243 | 306 |
| Street, from the garden | 195 | 202 | 263 |
| Room | 293 | 318 | 398 |
| Towards the sun | 201 | 212 | 273 |
| Cracked house, close | 312 | 314 | 360 |

| | Before | Rich | Limit |
|---|---|---|---|
| Most triangles, both houses whole | 95,885 | 95,165 | 150,000 |
| Most triangles, both houses fallen | 128,299 | 127,579 | 150,000 |
| Draw calls, both houses fallen | 67 | 71 | 100 |

The triangles are from 9 places in 16 directions each, with the brick cottage and the garden shed. The clouds are part of the sky, so their models are gone.

## Traced daylight and shadows

Added on 2026-12-26. The numbers of the table above are older, so compare only within this one. Milliseconds for one picture, measured the same way, the middle of 3 rounds.

| View | Plain before | Plain | Rich before | Rich |
|---|---|---|---|---|
| Both houses from above | 192 | 210 | 244 | 301 |
| Street, from the garden | 160 | 176 | 203 | 248 |
| Room upstairs | 230 | 258 | 283 | 354 |
| Room | 268 | 302 | 328 | 416 |
| House, close | 223 | 246 | 275 | 344 |

That is 11% more at the plain level and 25% at the rich one. The corners add 2 draw calls.

| Work of the processor | Before | After |
|---|---|---|
| Getting a fight ready | 251 ms | 492 ms |
| A frame while a house falls, middle | 0.5 ms | 1.1 ms |
| A frame while both fall, 95% of frames | 4.0 ms | 4.9 ms |

Since 2026-12-27 a worker follows the rays during a fight (`light-worker.js`, `wars_app/src/light.rs`), so they take none of the time of a frame. The first look, while a fight loads, still happens on the page. In the same scripted fight at the garden shed, the middle frame went from 1.6 to 0.9 ms of processor work, and the light from 0.6 to 0 ms.

New light starts to fade in about half a second after a wall breaks. After that, the house is looked at again no sooner than about 1.8 seconds after the look before, or 3.3 seconds at the plain level. The page does the work itself, a little in each frame, if the browser refuses the worker or it stops. New light then comes after about 2 seconds, or 3.5 at the plain level.

- **Rays go through a grid of 25 cm cells** and stop after 10 m. Only the way to the sun has no limit.
- **Only the house that broke is traced again**, with 2.5 m around it.
- **The outermost blocks of the picture stay open**, so the shader needs no test for the edge of the plot.
- **Hands use the front tenth of the depth** instead of a cleared one, or the corners would lose the world behind them.

## Surfaces and small shapes

Added on 2026-12-26. Surfaces are at every level: 512 texels where there were 256, uneven shine, dirt, streaks and new cracks.

Compared with the version before it, measured as above:

| | Change |
|---|---|
| Drawing at the plain level | 4% more in the garden, 3% more in a room |
| Drawing at the rich level | 2 to 6% more |
| Shapes instead of rich | 15% more |
| Draw calls | 2 to 4 more |
| A first fight that starts at once | 150 to 180 ms later |
| Memory for the surfaces | about 22 MB instead of 6 |

| Most with shapes, 5 places in 12 directions | Triangles | Draw calls | Limit |
|---|---|---|---|
| Both houses whole | 189,749 | 61 | 250,000 |
| Both houses fallen | 223,626 | 69 | 250,000 |

These are the four houses with the most triangles, each beside the brick cottage: another brick cottage, the villa, the town house and the mansion. Without shapes it was at most 145,642, and the limit is 150,000.

- **A house gets small shapes only if its `Home` has an `age`**, which also says how dirty it is. All ten have one.
- **Grass and leaves stand in rings around the player** and fade in before they are close (`sward.rs`, `foliage.rs`).
- **Parts of a house belong to zones** (`fine.rs`). Zones next to each other share a draw call.
- **The small shapes of a house are made after the fight has begun** (`small.rs`), a little in each frame, and only at the top level. Before the start they took over 100 ms.
- **A house that has come down loses its small shapes.** They begin to shrink away when three quarters of it still stand, and are gone at half. Rubble with all of them had up to 298,586 triangles.
- **Streaks on a wall cost no texture read of their own.** They use the stains, drawn out in height. A read of their own cost 2.5% of the whole picture.

## Skies

Added on 2026-12-26. Milliseconds for one picture against the flat clouds before, measured the same way with the grand mansion, whose sky has the most in it.

| View | Plain before | Plain | Rich before | Rich |
|---|---|---|---|---|
| Both houses from above | 195 | 198 | 300 | 293 |
| Street, from the garden | 160 | 163 | 236 | 238 |
| Where a fight starts | 161 | 168 | 226 | 237 |
| Room | 301 | 301 | 415 | 446 |
| Mostly sky | 116 | 123 | 183 | 191 |

The northern lights of the glass villa cost most: 9% more in a view of mostly sky, and 2% more in the street. Loading takes as long as before. The pictures of the clouds need about 20 MB of the graphics card, and painting them is one more draw call.

- **Clouds are painted into a picture, one small tile in each frame.** The first rough picture is there with the first frame, and a sharp one after some ten seconds. Then each picture takes about 40 seconds, and the two finished ones fade into each other.
- **Less time means smaller tiles**, never a coarser picture. At the plain level a tile costs 2 to 4 ms in software. The wind blows more slowly then, because a cloud that drifts too far from where it was painted loses its shape.
- **The picture is a disc**, so that the sky shader finds a place in it with one division. A wide strip needed trigonometry and cost up to 10%.
- **One grid of stars** with large and small ones, instead of two grids. It saved half of their 12 ms.
- **The northern lights are made of sine waves.** Reading 3D noise for them cost three times as much.

### Light under the skies

Changed on 2026-12-27, so that the colour of the sky no longer covers house, lawn and people. Only numbers changed, and there is no new texture read or pass. With the grand mansion at 1280 x 720 in software, the middle of 5 rounds went from 225 to 226 ms at the plain level and from 311 to 312 at the rich one. Both are within the noise.

- **Light on things is close to white** (`Daylight` in `sky/skies.rs`). The full colour of the sky is in `beam` and only tints the rays.
- **Rays and shafts are weak in front of near things** and as strong as before in front of the sky (`finish.rs`). The veil also made the shaded fronts brighter, so the light from sky and ground is stronger instead. That helps the plain level too.
- **Only what is almost white glows** below the sky: lamps and lit windows, from 0.94 instead of 0.84.

## Effects over the finished picture

Added on 2026-12-27. They live in the steps that were there before, so there is no new step, draw call or triangle. Milliseconds for one picture of 640 x 360 in software, the lower half of 14 rounds in turns with the version before:

| View | Plain before | Plain | Rich before | Rich |
|---|---|---|---|---|
| House, close | 126 | 124 | 167 | 159 |
| Garden | 115 | 117 | 150 | 154 |
| Room | 136 | 136 | 154 | 159 |

On average that is 0.4% more at both levels, less than the noise of about 3%. **A real graphics card was not measured.** There, the four new reads for each pixel count most.

- **Softer whites** are part of the tone of every shader (`GRADE`), so they show at every level.
- **Sharpening** reads the four pixels around each one, but not in the sky. It holds back where the contrast is high already, and never leaves the range of those five colours.
- **Light on edges and shade behind things** use the eight looks of the dark corners and two free channels of their texture.
- **Deeper dark tones** spare the darkest ones, or rooms and nights would be hard to see into.
- **Dropped:** blur of moving or distant things, colour fringes, more glow and one tint over everything. Outlines, warm light with cool shade, and a stronger rim were tried and look good, but change the style more.

## Walls first, and the simple level

Added on 2026-12-27. The walls, floors and roofs of a house are drawn twice: first only their distance, then everything in colour. What they hide then costs no colour. Before, a picture of a room worked out the colour of each pixel 2.7 times, now 1.7 times. **The picture is the same in every pixel**, at the plain and at the rich level.

Milliseconds for one picture of 1280 x 720, measured as below, the lower half of 5 rounds:

| View | Plain before | Plain | Simple | Rich before | Rich |
|---|---|---|---|---|---|
| Both houses from above | 211 | 194 | 179 | 306 | 279 |
| Street, from the garden | 219 | 199 | 178 | 327 | 301 |
| House, close | 236 | 215 | 195 | 351 | 318 |
| Room | 305 | 228 | 203 | 435 | 324 |
| Room upstairs | 266 | 226 | 195 | 386 | 326 |

It costs one more draw call for each house in the picture, and up to 13,000 triangles without colour while both houses stand. A house of which less than half stands does without, because low rubble hides little and has the most triangles.

What the other parts of a plain picture cost, found by leaving out one at a time: smooth edges (4 samples) 19%, daylight 10%, surfaces 9%, stains 8%, four shadow reads instead of one 6%. The colour of solid things together is 63%.

### Strips of the garden

`zones.rs` cuts the garden into strips of zones, and one call can only draw zones that follow each other. Every second strip runs backwards, so zones at the same distance touch at the end of two strips. From the back corner of your own garden, with every tool against the mansion, that saves 4 or 5 draw calls: 73 instead of 77 at the start of a fight, and about 95 instead of 101 at worst. That is the dearest view found so far, and no browser test looks from there. The number of triangles stays the same. Of a picture of 1280 x 720, at most 293 pixels change, where two surfaces lie at the same distance.

## Beyond the fence

Added on 2026-12-27. The land beyond the fence was part of the garden and used the shader for solid things. Now it is a mesh of its own (`wars_art/src/scenery`, `wars_render/src/scenery.rs`) with a shader of its own (`scenery/look.rs`).

Milliseconds for one picture at 640 x 360 in software, compared with the old land in the same minutes:

| View | Street | Plain | Forest |
|---|---|---|---|
| Garden, plain level | 4% less to 1% less | 5% less to 1% less | 12% less to 2% more |
| Garden, small shapes | 3% less to 1% less | 3% less to the same | 1 to 3% more |
| From 9 m up, above the roof | 2 to 4% more | 2% more | 8 to 17% more |

The other three came later that day, measured in the same way:

| View | Seaside | Town | Lake and park |
|---|---|---|---|
| Garden, plain level | 4 to 11% less | 1 to 8% less | 5 to 13% less |
| Garden, small shapes | 2 to 7% less | the same to 7% more | 2 to 8% less |
| From 9 m up, above the roof | 3 to 4% more | 8 to 9% more | 1 to 3% more |

| Most triangles, 5 places in 12 directions | Before | Now | Limit |
|---|---|---|---|
| Plain level, both houses fallen | 131,318 | 140,582 | 150,000 |
| Small shapes, both houses fallen | 206,833 | 218,919 | 250,000 |

The plain needs the most on the plain level. The other three stay below it, with at most 135,930 and 216,374.

There are as many draw calls as before, or up to 3 fewer.

- **Three texture reads instead of eight.** Most of the light is worked out at the corners. Tone and haze come from the same code as for solid things, or one would see where the plot ends.
- **Shadows on the ground are baked at load** into a texture of 512 x 512 (`shade.rs`), because the shadow map only holds the plot.
- **The land is sorted into slices around the middle.** A picture draws those in view, near things first.
- **It is drawn after the gardens**, which hide much of it, and before the sky.
- **Small parts are left out on slow PCs**, 600 to 6,500 triangles.
- **Water costs little.** Two reads of the pattern make its ripples, and nothing is mirrored but the colours of the sky.

## Storms

The sky and the light never change during a fight. `Frame::storms` adds what somebody ordered by phone, over one house. It shows at every level.

| Storm | How to tell it | Model | What moves below it |
|---|---|---|---|
| Tornado | rings that open up to a flat cloud | 1,368 triangles | 70 streaks of wind |
| Thundercloud | high, nearly black, with a bolt | 1,293 | 110 streaks of rain |
| Hail cloud | pale and icy, with icicles | 1,248 | 240 grains that jump on the lawn |
| Cyclone | a flat spiral with a hole | 1,104 | 210 streaks of wind, none in the calm middle |

| Part | Where | Cost |
|---|---|---|
| Clouds, bolt and tornado | `wars_art/src/tools/storm.rs`, `cyclone.rs` | 1 draw call for each storm |
| Rain, ice and wind | `wars_art/src/weather.rs`, all from the number of the drop and the time | 1 triangle for each drop, 1 draw call for all storms |
| No rain in a room with a roof | `roof` in the same shader, up to 8 boxes for each vertex | none that shows |
| Shadow on the house below | `shade` in `wars_render/src/weather.rs` | up to 352 triangles in 1 draw call into the shadow map for each storm |

- The shadow falls straight down, whatever the sun does. With the sun of most houses the true one would miss the house by far. The hole of a cyclone leaves a spot of sun, so one sees where it is calm.
- A test in `wars_render/src/weather.rs` keeps any two storms below 3,000 triangles.

## What kept it cheap

- **Cracks come from a texture** (`Cracks` in `texture.rs`, made at load). Computing them for each pixel cost much more.
- **The shade on the lawn is baked at load** (`yard.rs`) and read only on flat ground.
- **Distance is kept in the alpha of the picture** for rays and rim. It is too coarse for the dark corners, which read a copy of the real depth.
- **Rays and glow are drawn at a quarter of the width and height** and blurred there.
- **Grain and sharper floors belong to rich.** They read the detail texture more often.

## Measure a change

1. Build the viewer before and after the change with `cargo xtask web wars_art_viewer`, and keep both folders.
2. Open both in one Chromium. Set `window.PAUSED = true` before the page loads, so that only your calls draw.
3. Call `viewer.clouds(40)` and draw 420 small frames, so that the sharp clouds are ready. Then set `viewer.clouds(0.8)` for the plain level or `viewer.clouds(1)` for the rich one, as in the game.
4. Pick a view with `viewer.show("garden")` and `viewer.look(x, y, z, yaw, pitch, back)`, and the level with `viewer.rich(true)` or `viewer.rich(false)`. `viewer.fine(true)` adds the small shapes.
5. Draw with `viewer.frame(0.02, 1280, 720)`, then call `gl.readPixels` for one pixel. Without that the clock stops before the picture is ready.
6. Take turns between the versions for at least four rounds. Other programs on the machine change the result more than most effects do.
7. Read triangles and draw calls from `viewer.stats()`. For the worst case use `viewer.houses(3, 6)` and `viewer.act("both")`. Your house comes first and is always 3, the brick cottage, in the game. Houses count from 1.
8. Use `viewer.storm(false, "hail", 14)` for a hail cloud over the neighbour's house 14 seconds after the call. The other kinds are "tornado", "thunder" and "cyclone", and `true` takes your house. An age of -1 ends it.
9. Look at both pictures at full size, by day, at sunset, at night, in a room and with a broken house.
