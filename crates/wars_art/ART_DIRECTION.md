# Art direction

A harmless cartoon in a sunny, slightly wrong suburb. Tomasz asked for a style similar to Hello Neighbor. We take these general qualities from it and nothing else: bold saturated colour, exaggerated lines, crooked buildings and big simple shapes.

**Keep it original.** Do not copy the Neighbor (moustache, argyle jumper, long gloves), his house, its red basement door, the crow-man, or any logo, name or layout.

![The fight](../../docs/art/fight.jpg)

The pictures come from `wars_art_viewer`: run `cargo xtask web wars_art_viewer`, then `cargo xtask serve wars_art_viewer`. It shows a real fight between two houses, without the rules for winning.

## Rules

| Topic | Rule |
|---|---|
| Shape | Big, chunky, few. Nothing is perfectly square: walls lean 1 to 4 degrees, tops are wider or narrower than bottoms, roofs are oversized and sag. |
| Edges | Always soft. Use `Mesh::hexa` and `Mesh::block` with a visible bevel: 2 to 4 cm on furniture and trim, 4 to 8 cm on beams and stones. |
| Detail | Put it where players look: faces, hands, doors, windows, tools. Large walls get theirs from a [surface](#surfaces), never from triangles. Nothing in the garden comes from image files. The pictures in the menus are made by the game itself, with `cargo xtask pictures`. |
| Colour | Only from `palette.rs`. One leading wall colour per house, cream trim, one red accent. Vary planks and tiles by `shade(0.9..1.1)`. |
| Value | It must still read in black and white. The neighbour is the darkest or brightest thing near them. |
| Light | One sun per house, coloured shade, never black (see "The ten houses"). Each room has a warm lamp. |
| Danger | `HAZARD` orange and `ALERT` red are for threats only, like the ring where a piano will land. |
| Motion | Snappy and elastic: anticipate, overshoot, settle. Nobody is ever hurt, only dizzy, dusty or running in pyjamas. |

## The ten houses

![All ten houses](../../docs/art/houses.jpg)

Each house must be recognisable from its outline and from its main colour alone. `wars_homes::home` describes the look of a level and `wars_render` draws it.

| House | Outline | Colours | Garden | Fence to you; way to the door | Sky |
|---|---|---|---|---|---|
| Garden shed | crooked box, weather cock | teal, rust red | vegetables, scarecrow | white pickets, mended with a cupboard door; stones, then trodden earth | fresh morning, white heaps in deep blue |
| Holiday cabin | gable to the front, log ends, antlers | honey, moss green | pines, picnic table, campfire | split logs, a towel and socks; slices of a trunk | golden evening, sunbeams through gaps |
| Brick cottage | big chimney, dormers | brick, plum | well, rose arch, beehives | brick posts, cream bars, a sign against parking; brick, dead straight | rainbow in front of a shower that leaves |
| Bungalow | flat roof line, carport, garage with a star | mint, coral | flamingo, paddling pool, parasol | wire mesh, a hole that the dog dug, your shoe; concrete slabs | hot noon, one gigantic thunderhead |
| Beach house | balcony on posts, two dormers | sky blue, sea green | sand, palms, boat, sea all around | driftwood, ropes, a buoy; old boards on the sand | pink sunset, clouds lit from below |
| Garden villa | three dormers, climbing roses, glass room | lilac, slate | clipped hedges, fountain, hedge snail | trellis, plants clipped alike, a measuring staff; gravel in an even curve | peach sunrise, hundreds of tiny clouds |
| Town house | stepped gable, bay windows | navy, plum, cream | iron fence, lamps, tall neighbours | black railings, an aerial and its cable; black and white tiles | blue dusk, thin moon, first stars |
| Farmhouse | thatched house that ends in a red barn | cream stone, barn red | hay, tractor, wind pump, pumpkins | farm wire, your football stuck on a post; ruts of the tractor | long rolls of cloud in red and gold |
| Glass villa | flat slabs, wooden slats, two glass rooms | white, dark metal | long pool, sculpture, light globes | steel cables, lamps, a windsock for the helicopter; wide white plates | violet twilight with northern lights |
| Grand mansion | two towers, balcony, crest | plum brick, grey stone, slate | fountain, statue, lamps | stone balusters, a giant mousetrap; a broad drive between kerbs | giant moon, silver clouds, Milky Way |

- The simulation knows only straight walls. `Crook` bends the drawn house, and the bend fades out while a piece moves away, so rubble lies where the simulation has it.
- Roof edges, dormers, towers and furniture are fixed to the nearest piece of the house and fall with it. A new part of a house must do the same.
- Furniture, lamps and pictures have bodies of their own and stay whole. What is fixed to a piece shrinks with it when the piece crumbles into rubble.
- Furniture is decoration and pays nothing. It is drawn only when the house is broken or the player is inside. Rooms farther than 4.5 m from the eye show copies without small things (`wars_render/src/rooms.rs`), and rooms outside of the picture are left out. Skirting boards, door frames and curtains come from `wars_homes/src/trimmings.rs` in short lengths, each held by the wall behind it. [All furniture](../../docs/art/furniture.jpg), [rooms](../../docs/art/rooms.jpg).
- Each neighbour has [one thing that nobody else would own](#one-thing-of-their-own), in the front room.
- The fence between the gardens belongs to the neighbour (`Between` in `garden/between.rs`) and fills a third of the first picture. It tells one thing about them, once, near the place where the player looks at the start. The outer sides are a `Fence`.
- One must see through it, at least as well as through pickets, and it has no wall at its foot, because toy cars and animals pass below it. Extra things stay closer than 0.6 m to it and belong to one length, so that they sink with it.
- The way to the front door is a `Way` (`garden/ways.rs`). It starts at the door that the level has. Your own stones end where you stand at the start.
- Garden things stay clear of the paths and of the places for the tools. `cargo test -p wars_homes` checks this.
- A house without a look of its own gets a plain one.
- Garages, sheds, patios and other parts around a house share its colours but keep an outline of their own. All of them together stay below 8,000 triangles, furniture not counted.

### One thing of their own

It tells the joke of the quarrel in `wars_levels/data/neighbours.json` without words. The things are in `wars_homes/src/furniture/personal.rs`.

| House | Room | Thing |
|---|---|---|
| Garden shed | den | a stove hidden below a wheelbarrow, letters with red stamps held by a garden fork |
| Holiday cabin | living room | a tent on the rug with a broom for a pole, boots in front |
| Brick cottage | living room | a board with a photo of your car and red threads, binoculars at the window |
| Bungalow | lounge | four chewed shoes on a shelf like cups, the dog's basket below |
| Beach house | surf room | a bed made of drink crates and your ladder |
| Garden villa | salon | shelves of green folders, a model of your hedge with a ruler |
| Town house | parlour | a tower of televisions, one shows your washing; one worn chair |
| Farmhouse | kitchen | the hen's nest in the best armchair, a heart balloon, your football |
| Glass villa | living room | a model of your garden with a helicopter, your house in the bin |
| Grand mansion | salon | a portrait of the mole with darts all around it, a molehill through the rug |

- The thing faces the front wall, because one sees it from your garden once that wall is gone. Nothing high stands in front of it.
- From there the rooms show their simpler copies. A part below 0.5 m or thinner than 12 cm is gone, so the joke must work without it.
- It takes the place of an ordinary piece, so a house has at most 500 triangles more for it.
- Your own house is the same cottage as Mr Nowak's. `wars_homes::own_home` leaves his board and binoculars out.

## Characters

Pear bodies, tiny legs, huge hands and feet, big noses, wide-apart eyes, heads about a third of the height. Each neighbour must be recognisable from their outline alone, and from the bare head without hat and hair.

![The ten neighbours](../../docs/art/neighbours.jpg)

`Kind::NEIGHBOURS` lists them in the order of the houses. Only one is in the picture at a time.

| House | `Kind` | Look | Bare head | At rest |
|---|---|---|---|---|
| Garden shed | `Homeowner` | wide and top-heavy, dressing gown, one bunny slipper, curlers | wide jowls, sleepy lids, one tooth | one hand scratches the belly, the other the neck |
| Holiday cabin | `Camper` | rucksack taller than the neck with a rolled mat on top, wide hat, long socks in sandals | round head, black beads for eyes, full beard | bent under the load, a fist around each strap |
| Brick cottage | `Pensioner` | bent, cardigan, glasses as big as saucers, flat cap, slippers | small chin, long thin nose, big ears | hands on the back, the nose follows a stone that flies over |
| Bungalow | `DogOwner` | pink tracksuit, hair like a fountain, lead around the neck, ball thrower at the hip | eyes wide open, a row of teeth | deep in the knees like a goalkeeper, looks for the ball |
| Beach house | `Surfer` | beanpole with a haystack of hair, open shirt, shorts, sun cream on the nose | long box, one eye shut, two big teeth | arms hang down, the head sinks until he wakes up |
| Garden villa | `Gardener` | long legs, very wide straw hat, hose for a sash | a drop upside down, nose like a carrot, mouth like a line | holds the chin and looks up for a thought |
| Town house | `TvFan` | patchwork quilt for a cape, headphones with two aerials, square glasses | square head, tiny pupils, round mouth | holds the quilt shut, does not blink |
| Farmhouse | `Farmer` | barrel in dungarees and rubber boots, moustache like bull's horns, a hen on the straw hat | heavy square jaw, white brows, round red nose | one thumb behind the strap, one hand at the hat for the hen |
| Glass villa | `Millionaire` | huge shoulders on thin legs, whipped-up hair, fluffy collar, sunglasses, gold chain | pointed chin, small nose, painted lips | nose up, a hand on the hip, the other held out |
| Grand mansion | `PestController` | round orange suit, snout, tank and a dish on a pole | one long brow, one eye half shut | like somebody in a duel, hands ready beside the hips |

The dog cannot fight. It has fewer moves.

- Start a new person with the bare head: `Skull` for its shape, then eyes, nose, brows and mouth. No two neighbours share one of them. The rest pose is a `Manner` in `characters/motion.rs`, and no two share that either.
- Only coarse clothes are `cloth`: canvas, tweed, denim, straw. Wool and towels are `felt`, smooth clothes `paint`. One weave on everybody looks like plastic.

### Your family

`Kind::FAMILY` lists the people who fight for you. They have the same moves as the neighbours. The player mostly sees them from behind, 3 to 12 m away, so judge them from there.

| `Kind` | Look | Idle |
|---|---|---|
| `Grandpa` | long and bent like a hook, bald with two white wings of hair, pointed beard, monocle, brown trousers up to the hump | strokes the beard, then shades one eye and looks for a target |
| `Son` | 1.25 m, stick legs, yellow cap on backwards, cream shorts, red sneakers | hands behind the head, kicks at the grass |

- The mark of the family is a yellow scarf with teal stripes (`scarf` in `characters/people.rs`) over a teal checked shirt, like your own sleeves. No neighbour may wear it, and every new member of the family must.
- Its end hangs down the back and flies up when they run (`tail` in `characters/motion.rs`).
- They come on top of a neighbour, so they stay cheaper than any of them: at most 2,700 triangles, about 900 from afar and about 400 in the shadow.

### Moves

| Action | Use it for |
|---|---|
| `Idle`, `Walk`, `Run` | what it says |
| `Aim`, then `Throw` | a rock; it leaves the hand after 0.07 s |
| `Phone` | dials for a second, then shouts and waves the plane in |
| `Operate` | cranks the catapult |
| `Repair` | hammers at a wall |
| `Hide`, `Gloat` | crouches with both hands over the head; dances after a good hit |
| `Warn` | before a special move: crouches and rubs both hands, then swings an arm round with the other fist on the hip. The move begins at `WARN_SECONDS`, so a shorter warning starts later in it |
| `GiveUp` | waves a white tea towel on a wooden spoon slowly from side to side, the other hand up; the towel comes by itself |
| `Carry` | holds the net, the rug, its cord, the folded cardboard or barbecue, the remote control, or the speaker on a shoulder, also on the run; `held_at` says where it is |
| `Dance` | hips to one side and an arm up on every beat, 100 beats a minute (`BEAT_SECONDS`); second 0 is a beat |
| `Fall` | topples over and gets up again, 3 s in all |

- A change of action takes 0.15 s. The renderer does this by itself.
- The rock, phone and hammer come by themselves too. `Person::throws` puts something else in place of the rock. They are larger than yours, because a neighbour has huge fists.
- A new move goes into `characters/fight.rs`. Take all places from the measurements of the `Rig`, so that it fits other bodies. `clear`, `belly` and `back` keep hands out of hats and bellies, and people on top of the lawn when they lie.
- How somebody walks and stands is a `Manner` in `characters/motion.rs`.
- To see them, open the scenes "Neighbour", "Everybody" and "Your family" of the viewer.

## Animals

![Animals](../../docs/art/animals.jpg)

- `animals` has the mole, the dog, the goat and a swarm of bees. Like people, they face +Z and have one draw call each.
- `Animal::new(kind)` builds one. `AnimalAction` has their moves.
- The place of the bees is the middle of the swarm, about 1.6 m above the ground.
- The dog carries what it steals (`Loot`). The mole comes out of a `Molehill`.
- Steps follow the speed (`animals/gait.rs`), so feet do not slide.

## Surfaces

Each `Material` has a layer of close-up detail with relief that catches the light. It is made in code (`detail.rs`), costs no triangles and stays in place when a wall breaks. So choose the material first, and model only what changes the outline.

| Material | Use it for |
|---|---|
| `Bricks`, `Stone`, `Boards`, `Plaster` | walls, chimneys, floors, ceilings |
| `Paper` | wallpaper: stripes with small flowers, in a lighter tone of the colour |
| `Tiles` | roofs |
| `Wood` | furniture, doors, handles; grain runs along the vertex's axis |
| `Cloth`, `Fur` | clothes, sofas, curtains, rugs; hair, animals, thatch |
| `Leaves`, `Grass` | trees, hedges; lawns |
| `Grit`, `Soft` | soil and rough stone; sand, petals |
| `Paint`, `Shiny`, `Glow` | skin and paint; metal and glass; lamps |

- The colour of a vertex stays the main colour. A layer makes it lighter and darker by equal parts.
- A layer covers 0.4 to 4.6 m and then repeats. Broad stains from the other pattern hide the repeats.
- A test checks that all layers tile and keep the brightness.
- Each layer has its own uneven shine. `Home::age` says how much dirt and how many streaks a house has.

## Small shapes near the player

Only PCs with time to spare draw them, so nothing that the player needs may be one of them. They have no collisions and disappear beyond 6 to 9 m, on the neighbour's house beyond 60 to 80 m.

| Shape | Where |
|---|---|
| Standing grass | `sward.rs` |
| Loose leaves on trees and hedges | `foliage.rs` |
| Gutters, edges of tiles, ridge tiles | `wars_homes/src/fine.rs`, in `Home::fine` |
| Sashes, slats, hinges, knobs, steps, loose bricks | `wars_render/src/fine.rs`, from the openings of the house |
| Boards, splinters and bricks where a wall broke | `wars_render/src/torn.rs` |

- What the player sees from far away belongs in the house itself, not here.
- `Home::age` says how much weather a house has seen, from the spotless glass villa (0.05) to the garden shed (0.85). It sets the dirt, the moss and the streaks.
- Only windows in walls without bricks get a small roof (`Coat::hoods`).

## Beyond the fence

`scenery` holds the places around the plot: a village street, an open plain, a forest below mountains, a small place at the sea, the middle of a town, and a park at a lake. Every fight gets one at random with another seed, so houses, trees and cars stand elsewhere each time. `wars_homes::places` says which places suit a house. Free play can choose any of them.

- It is only a view. Nobody gets there and nothing there breaks.
- Everything is one mesh for a look from the gardens. Things have no backs, and what is far away has few corners.
- Leave the strips beside the plot free up to 19 m from the middle, because trucks and cranes drive there. A test checks it. So each place has a road or a track on both sides.
- Lay out a scenery for a plot that is 12 m wide on each side. A wider one pushes everything outwards by itself.
- Take colours from `Land` and `trees` of the house's `Grounds`, so that the place suits its sky.
- `kit::fine` marks what only fast PCs draw: window bars, eaves, pickets. A place must look complete without it.
- Movement is slow, small and far away (`Motion`, `smoke`). Nothing may look like something that was thrown.
- The highest mountains and the train are behind the neighbour, where the player looks most.
- Water is a shiny surface lower than -0.1 m, and the shader draws ripples on it. `water::Water` lets the land sink below it and lays a beach along it. Put things there with `Water::beach`, not with `Ground::height`.
- The seaside and the lake have their water on one side of the plot, chosen at random, so that the other side shows something else.
- To add a place: a file with `build`, a line in `Kind`, a line in `wars_homes::places`, and in `wars_ui` a line in `PLACES` and one in `arsenal.css`.

## Tools

![Tools](../../docs/art/tools.jpg)

![Machines](../../docs/art/machines.jpg)

- `tools` has the things that the neighbours use. All sizes are in metres and all of them are built once.
- `things.rs` lists all things without joints. A new one needs a line there and a line in `wars_app/src/things.rs`.
- Machines look back at you. Eyes and a mouth come from what the thing has already: lamps, a grille, a drum with a sock.
- Whoever aims a machine looks at its back. Put dials, levers and hoses there.
- Water, wind and beams are one metre long along +Y, to be stretched. They throw no shadow.
- Tools are home-made. Show what each part was before: bicycle wheels, a washtub, bed springs.
- `catapult`, `plane` and `hands` have joints, and each hand is a model of its own. Their `pose` function returns the matrices, as for characters.
- The other tools do not have joints. The origin of a load is its middle, because it turns when it falls.
- A rock in the hand is smaller than in flight. If not, it hides the target.
- What you carry is held by the hands of `tools/hands.rs`: `Hold::Thing` lies on the palm (a pan is held by its handle), `Hold::Tool` is for both hands and has its grip at the origin. `Hold::Cord` is a string in both fists that ends somewhere in the world.
- `Hand::around` puts a hand around a place, along a direction. Use it for something that lies between both hands, so that the thing moves with them.
- Your own hands are natural and lightly cartoon: four fingers and a thumb, real proportions, smooth skin, a watch on the left wrist and rolled sleeves. Keep small things off the skin, because the hands are always near the eye.
- The skin is one closed surface (`tools/hands/skin.rs`): a coarse cage around the bones, smoothed once at load. A corner near a joint follows two bones (`Vertex::follow`). Its rest pose is half bent, because a joint loses thickness when it bends far from there.
- A `Grip` in `tools/hands.rs` says how far each finger closes. Look at a new one from the front and from the side: no finger may go through the thing.
- The hands stay in the lower half of the picture. Only a throw and a hammer blow go higher.
- Each storm is one model with joints (`tools/storm.rs`, `tools/cyclone.rs`). One must tell the four kinds apart from the other garden by outline and by value: funnel, black heap, pale heap with icicles, spiral with a hole. They must stand out from a bright sky and from the night.
- The parcel (`tools/gift.rs`) means help, so it has a red bow, and nothing on it has the colours of a threat. It has one draw call, and its parachute another. The parachute throws no shadow. It swings by its height, so it needs no clock (`wars_app/src/things.rs`).
- Thin cloth has two sides a few millimetres apart. The copy for far away merges points in the same place, and both sides would get the light of one.
- The test `models_stay_small` has a triangle limit for each tool.

![Hands](../../docs/art/hands.jpg)

## Blasts and clouds

- `wars_app/src/blasts.rs` has one table entry for each thing that goes off and for each cloud that lingers. Each has a shape in colours of its own, so that it can be told apart from 12 to 20 m away.
- An entry is a list of `Spray`s: a `Shape`, colours, sizes and speeds. A new `Shape` needs a branch in `SPRITE_FRAGMENT`.
- Use few large puffs. A blast has up to 28 sprites, and one that comes in eights up to 12.
- A lost bathroom has a fountain (`blasts::pipe`) that rises over the roof for 12 seconds and then drips. A lost kitchen puffs steam, a living room papers and a bedroom feathers. Within 5 m of the room there are only drops, so that nothing hides the ruin from whoever stands in it.
- `effects::Sign` stands over whoever warns of a special move. It must read from 20 m: dark spikes around a pale disc that fills like a clock, all of it growing. It is one more sprite, so it costs no draw call, and it shines by itself at night. It never flashes. With "Less flashing" it does not tremble either. Green means repairs, which harm nobody.
- `special` in the same file has the end of that sign. `gift` has the moments of a parcel, and `BOUNCE` is what hits a house under shelter.
- At most one flash in 0.4 s, however much goes off. "Less flashing" leaves all of them out, so nothing may depend on a flash.
- Fire is orange, then soot. It harms houses and nobody else.

## Light and air

![Before and after](../../docs/art/light-before-after.jpg)

| Part | Where | On a slow PC |
|---|---|---|
| Colour and contrast, haze that starts at 15 m and glows towards the sun | `shader.rs`, solid and sky | yes |
| Traced daylight: how much sky each half metre sees, and the sun that things throw back. New after a wall falls | `daylight.rs`, `wars_render/src/daylight.rs` | yes, but it arrives later |
| Softer whites: bright places come close to white slowly, so a pale fence in the sun keeps its boards | `GRADE` in `shader.rs`, solid, sky and scenery | yes |
| How bright the world is, for all houses at once | `BRIGHTNESS` in `shader.rs` | yes |
| Light from the sunny lawn on what is low, sun through leaves and grass | `shader.rs`, solid | yes |
| Shade on the lawn around houses and things, baked at load. That of a house fades as the house falls | `yard.rs` | yes |
| The painted clouds in glass, metal and enamel | `shader.rs`, solid | yes |
| A sky of its own for each house, with clouds that have depth, see [Skies](#skies) | `sky/`, `wars_render/src/sky.rs` | yes, but the clouds change more slowly |
| Leaves and blades of grass in the wind | `shader.rs`, vertices | yes |
| Smoke around the eye: the haze begins at the eye and the sky goes pale, so one still sees dimly out. No sprites, so it is free (`Frame::smoke`) | `shader.rs`, solid and sky | yes |
| A skin like a soap bubble on a house that nothing can break (`Frame::shelters`). It stays pale enough that one still sees holes and cracks | `shader.rs`, solid | yes |
| Pollen by day, fireflies by night | `effects.rs` | yes |
| Tornado, thundercloud, hail cloud and cyclone over one house, only from weapons, each with its shadow on that house. The sky itself never changes in a fight | `weather.rs`, `tools/storm.rs`, `tools/cyclone.rs`, `wars_render/src/weather.rs` | yes |
| Dark corners where things meet, up to 22 m away | `finish.rs` | no |
| Shadows with softer edges the farther a thing is from its shadow | `shader.rs`, solid | no |
| Fine grain on surfaces closer than 5 m, sharper floors at a slant | `shader.rs`, `gl.rs` | no |
| God rays past roofs and trees, shafts from windows, a glow around lamps and lit windows, a darker rim. Things close to the eye get few rays, and pale walls or sand no glow | `finish.rs` | no |
| Finer detail, a little light on outer edges, soft shade behind what stands in front, deeper dark tones, and grain that one hardly sees | `finish.rs` | no |

- What a slow PC leaves out goes in two steps, first `AutoResolution::shapes` and then `AutoResolution::extras`, before the picture gets less sharp. So nothing that the player needs may depend on it.
- [What each part costs, and how to measure it](../../docs/graphics-quality.md).

## Skies

![All ten skies](../../docs/art/skies.jpg)

- Each house has one sky, which never changes in a fight. Only the clouds drift. In free play the player can put any sky over any house. No weapon changes the sky.
- The style is a big animated film: huge sculpted clouds, rich colours, natural wonders larger than life. No alien planets.
- A sky is one constant in `sky/skies.rs`: colours, sun or moon, clouds, extras and the light that it gives to the garden. `wars_homes::sky` says which house has it.
- Compose a sky for the place where the player starts. From there the neighbour's house reaches from 32 degrees left to 12 degrees right, so the best part belongs to the right of it.
- In the evening, at dawn and at night the sun or moon stands ahead and to the right. That puts the front of the house into the shade, so raise the light from sky and ground until the front keeps 60% of its brightness. The light comes from 25 to 40 degrees up, even if the drawn sun is lower. Otherwise shadows cover the whole plot.
- The sky keeps its strong colours, but what is under it keeps its own: grass is green, a cream wall is cream, skin is skin. So `sun`, `sky` and `ground` of a `Daylight` are close to white, with only a hint of the sky: evening sun warm and its shade slightly cool, night cool. The strongest channel of `sun` is at most three times the weakest (linear). `beam` holds the full colour, for the rays in the air only.
- Clouds are walked through in 3D and painted into a picture of the whole sky, a small part in each frame. Two finished pictures fade into each other while the next one is painted. Sun, moon, stars, northern lights and rainbow must stay sharp, so they are drawn in each frame.
- Look at a new sky in `wars_art_viewer`, where `viewer.clouds(40)` paints it at once. Then look at a storm in front of it: one must still see it.

## Light in a house

- Daylight comes in only through windows and holes, so a room is darker the farther it is from one. Nothing smaller than half a metre counts. Every place keeps a small share of the light (`DARKEST`), so that nobody gets lost.
- The highest lamp of a room lights that room only. A box around the room keeps the light off the other side of the wall. The lamp goes out when the piece that holds it falls.
- So every room needs one thing with `Glow` near its ceiling. `wars_render/src/lamps.rs` finds it.
- Glass throws no shadow, so the sun falls into the rooms. From inside one sees through the windows. From outside they are painted, because the rooms behind them would cost too much.

## Limits

These are ceilings for the whole screen, chosen for a 2018 laptop without a graphics card. They are targets until measured on one.

| Item | Limit |
|---|---|
| Triangles on screen | 150,000. With the small shapes near the player, which only faster PCs draw, 250,000 |
| Draw calls | 100 |
| Small house / big house | 15,000 / 45,000 triangles, furniture not counted |
| One piece of furniture | up to 1,200 triangles, a large set such as a laid table more; `wars_homes` tests the limit of each |
| Character | 4,000 triangles, 16 joints, one draw call |
| Textures | made at start-up: one 128 x 128 pattern and 16 layers of 512 x 512 with close-up detail, one 512 x 512 sheet with cracks, up to four pictures of the clouds with at most 1280 x 1280, one 3D picture of noise for them, one 160 x 256 shade map of the lawn; one 1024 shadow map and a kept copy of its still parts. The finishing pass needs a picture of its own with four samples, one without, and two at half and two at a quarter of the width, and one for the depth. The daylight is a 3D picture with one texel for each half metre of the plot, up to 20 high |
| Sprites | 512 in one draw call: 256 for dust and chips, 256 for blasts and what lingers |
| Downloaded art files | none |

The kept copy holds soil, garden and a standing house. A frame copies it and adds only what moves. A piece must move 4 mm before its shadow is drawn again, and thin pieces throw their shadow with one side only.

Measured in the viewer with the brick cottage and the garden shed on 2026-12-23, from 19 places in 16 directions each, in thousands of triangles. The second pair of columns has seven more machines in the garden.

| | Most | Draw calls | Most with machines | Draw calls |
|---|---|---|---|---|---|
| Both houses whole | 106 | 54 | 112 | 76 |
| After two planes and two stones | 122 | 54 | 129 | 76 |
| Both houses fallen, all soil below them gone | 143 | 71 | 149 | 91 |

The last row is worse than a real fight: the button in the viewer digs away the ground below both houses. In that case a frame that draws a part of the kept shadow map has up to 153. In the other rows such a frame adds nothing.

- Sides of walls that touch another piece or look into a room are drawn only once a piece has moved 1 cm or the eye is inside (`Skin` in `wars_render/src/dress.rs`).
- A frame draws only one of the two shadow maps, and the kept one in three parts: two for the soil, one for the garden and the houses (`wars_render/src/shadows.rs`). The lawn throws a shadow only near a hole, and things fixed to a house only if they are broad, like a roof over a door.
- Rooms have three copies (from 4.5, 9 and 15 m), garden zones two (7 and 14 m) and tools two (5 and 12.5 times their radius). Judge each copy from the distance where it starts.
- The garden is cut into zones, and the ones behind the eye are left out (`wars_render/src/zones.rs`).
- People have a coarse copy (about a third of the triangles) for shadows and from 22 m on.
- Dust closer than about 1.5 m fades out, so that it never hides the whole picture.
- Things in the garden fall into a hole when the soil under their foot goes, and then lean a little. The renderer does this by itself from `set_soil`.

Not allowed: full-screen passes other than the one in `finish.rs`, real-time reflections, shadow maps for more than one light, image textures, per-frame changes to static models. If a PC is slow, lower the resolution first, then stop redrawing the shadow map.
