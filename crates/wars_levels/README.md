# wars_levels

The houses, the plot that two of them share, prizes and building materials. Everything is plain data with no engine types.

| File | Holds |
|---|---|
| `data/houses/*.json` | One neighbour's house each. You live in the brick cottage, see `Campaign::pair` |
| `data/rules.json` | Winning share, prizes, sizes of the gardens, building materials |
| `src/parts.rs` | The boxes that a house is built from, and its chimneys |
| `src/plan.rs` | Turns the rooms of a house into boxes: footings, floors, walls, doors, stairs, ceilings, roof |
| `src/rooms.rs` | The rooms of a house and which boxes belong to each |
| `src/plot.rs` | Puts two houses front to front, with the fence at z = 0 |
| `src/support.rs` | A quick estimate of what stands, for the checks |
| `src/check.rs` | Finds mistakes in the data |

A house is described around x = 0, z = 0 with its front to the south (+z), and it needs a door there.

## Houses with rooms

Houses grow along the street. The first two have one floor. The third is 10 x 8 m with two floors and ten rooms, and so is the main block of all later ones, which get more and more parts around it (see "Parts around a house"). Each block has a `plan`, with one entry for each floor:

- `rooms`: an `id`, an `area` as `[west, north, east, south]`, and the sides that have a `windows` entry. A side can come twice for two windows. Its outer walls can have a material of their own in `walls`, such as the glass rooms of the glass villa. The rooms of a floor must fill the block without gaps. They meet in the middle of the wall between them.
- `doors`: the `room`, one of its sides, and the place `at` along the wall. A door on an outer side leads to the garden. One on an inner side is an open passage.
- `stairs`: their place in x, where the `foot` and the `top` are in z, and the number of `steps`.

`House::rooms` gives each room as a box. Its ids, such as `cottage.s0.living`, are the start of the ids of its walls and its floor. `tests/rooms.rs` checks that a person can walk to every room, also up the stairs. Furniture and wallpaper for the rooms are in `wars_homes/src/looks`.

`toughness` in a house says how hard both houses are to break in the fight against that neighbour. The first house is a wreck, so that rocks alone can win. Use it to set the length of a fight, also after a change of a house's size.

## Parts around a house

The first of the `blocks` is the main house. The others are its garage, shed, patio, barn and so on:

- `joins` names a block that this one touches, and the shared side gets no wall of its own. Without it the part stands alone.
- `open` is for a roof on posts, such as a patio or a carport.
- `since` is the number of the fight from which the part is there. Only your own cottage uses it: a garage from the 4th fight, a shed from the 6th and a patio from the 8th. `Campaign::own` holds that cottage for each fight.

| Fight | Main house | Parts |
|---|---|---|
| 1, 2 | One floor | None |
| 3 | 10 x 8 m, two floors | None |
| 4, 5 | The same | One: a carport, a beach hut |
| 6 to 8 | The same | Two: patio and greenhouse, garage and shed, wood store and barn |
| 9, 10 | The same | Three: garage, cabana and pool house; orangery, coach house and pavilion |

All parts count towards the 70% by their weight. They stay behind the front of the house (z = 4), because machines stand before it, and the plot grows with them (`beside_annex` in `rules.json`). `outline` is the main house and `whole_outline` has everything. Coats, gates and furniture of the parts are in `wars_homes/src/looks`, with shared pieces in `annexes.rs`.

Long walls without a window break in one piece, so put a window into a stretch of 5 m. After a change, compare the house with the others:

```sh
cargo run --release -p wars_sim --example hits farmhouse
cargo run --release -p wars_rival --example duel farmhouse 16
```
