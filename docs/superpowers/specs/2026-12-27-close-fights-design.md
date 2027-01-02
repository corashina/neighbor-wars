# Closer and more exciting fights

Status: Tomasz agreed to all of it on 27 December 2026. Steps 1 to 3 are in the game.

Marks, as in [docs/plan.md](../../plan.md):
- **[T]** Tomasz decided or agreed to it.
- **[C]** Claude chose it. Tomasz can change it.

All numbers are start values for the first play test. The builder may tune them, unless they are marked [T].

## 1. What we want and why

Tomasz asked for ways to improve the game. The weakest point is that fights are decided too early. We measured 80 fights of the scripted average player on 26 December 2026, 8 against each neighbour:

| | Measured | Goal [T] |
|---|---|---|
| The lead changes, by at least 5 points of damage | 13 of 80 | at least 1 of 3 |
| Whoever leads at half time wins | 69 of 80 | at most 7 of 10 |
| The player wins | 76 of 80 | the last neighbour wins about half, the first four stay easy |
| Length of fights 2 to 10, middle | 4.1 to 7.2 minutes | 4 to 8 minutes |

Scripts only show that fights are close. Whether they are fun is for people to say.

**Not goals [T]:** new tools, new houses, looks, menus and speed.

**It has failed if**
- Falling behind on purpose is a good plan.
- The parcel decides the fight without any skill.
- The player does not notice why something changed.

## 2. The four steps

Each step can be played, and Tomasz is asked before each merge **[T]**.

1. The parcel, and the last 15 seconds
2. The ten special moves
3. Rooms that matter
4. Harder neighbours, the offer after two losses, and the final balance

After step 4, three to five friends of Tomasz play it **[T]**.

## 3. The parcel (step 1)

A side that is 20 points of damage behind gets a parcel, once in a fight, by the same rule for both sides **[T]**. "Behind" means that 20% more of its own house has come down than of the other one.

| | |
|---|---|
| Where | On the lawn between the house and the fence, always at the same place: 1.2 m to the side and 3.4 m from the fence. Both sides see it, and a rock reaches it **[C]** |
| How it comes | On a parachute, for 6 seconds. Nothing hurts it in the air **[C]** |
| Opening | Hold the use key beside it for 3 seconds **[T]**. Letting go starts again from nothing, like every repair **[C]** |
| Smashing | One rock of the other side, or anything stronger, that lands within 0.6 m **[T] a rock, [C] the distance**. What your own side throws does not hurt it **[C]** |
| Nobody opens it | It stays **[C]** |

Once it is open, it can't be smashed, and its owner picks one of three things **[T]**:

| Help | What it does |
|---|---|
| `Machines` | All your machines are whole, full, switched on and ready at once |
| `Call` | Your next phone call is free |
| `Shelter` | Nothing can break your house for 15 seconds. Cracking rooms wait for that time |

- The fight goes on while you pick. The keys 1 to 3 pick, and choose no tool until then **[C]**.
- A help that would do nothing is grey: `Machines` without a machine, `Call` without a tool by phone **[C]**.
- The helps of your family never open it and never smash one **[C]**. Only the two neighbours do.

## 4. The last 15 seconds (step 1)

After a win you get 15 seconds to flatten what is left **[T]**.

- You have only the tools that you brought. They have no waits, and calls are free **[T]**.
- There are no extra coins **[T]**. The coins and the prize are settled at the moment of the win.
- The neighbour gives up and waves a white tea towel **[T]**. They do nothing else, their machines stop, and nothing can break your house any more **[C]**.
- You can skip it **[T]**. Whoever pauses sees the result at once, as before **[C]**.
- After a loss there is no such ending, and you can start again right away **[T]**. The result shows after 4 seconds, as before.

## 5. The special moves (step 2)

Each neighbour makes one special move, once, when half of the damage that they can take is done **[T]**: at 35% of their house. They use only tools that are in the game **[T]**.

| Neighbour | Move | How you stop it |
|---|---|---|
| Homeowner | Throws five gnomes in a row | Knock them over |
| Camper | Three quick slingshot shots | Knock them over |
| Pensioner | Drags out a second catapult | Break it |
| Dog owner | Whistles for three dogs | Order a pizza |
| Surfer | Empties the whole potato cannon at once | A mattress |
| Gardener | Repairs everything very fast for 20 seconds | Knock them over |
| TV fan | The laser sweeps across the whole house | A mirror |
| Farmer | Sends all the goats together | The hose |
| Millionaire | Calls the plane and the crane together | Fireworks |
| Pest controller | Copies the tool that hurt them most | The usual answer to that tool |

All of this table is **[T]**. The warning lasts 6 seconds for the first four and 3 seconds for the others **[T]**. A well-aimed rock during the warning delays every move **[T]**.

## 6. Rooms that matter (step 3)

When one of these rooms falls, its owner feels it for 60 seconds, and then no more **[T]**. Without that limit, the side that is losing would get weaker and weaker.

| Room | What its owner feels |
|---|---|
| Kitchen | Tools in the hand take a quarter longer to be ready |
| Living room | Phone calls take 10 seconds longer |
| Bathroom | A pipe bursts, and machines take a quarter longer to be ready |
| Bedroom | A hit keeps a person on the ground for 5 seconds instead of 3 |

- Where a house has no such room, a similar one takes its place **[T]**. The farmhouse has no living room.
- Four small signs without text stand under the damage bar of each house. A sign blinks when the room cracks, and is grey once the room is lost. The sign also shows beside the aim when you aim at that room **[T]**.

## 7. Harder neighbours (step 4)

- The first four stay easy. From the fifth on it gets harder, until an average player loses about half of the fights against the last one **[T]**.
- After two losses in a row against the same neighbour, the game offers to make them a little slower. You can refuse, and the prize stays the same **[T]**.
- Free play has every rule of this document except that offer **[T]**.

## 8. Contract of step 1

`wars_tools`, new file `gift.rs`. The word "parcel" is taken by `wars_core::Parcel`, a piece of furniture.

```rust
pub enum Help { Machines, Call, Shelter }

/// The parcel of one side.
pub struct Gift { pub owner: Owner, pub at: Vec3, pub state: GiftState }

pub enum GiftState {
    /// It hangs on its parachute and lands in `left` seconds. `at` is in the air.
    Comes { left: f32 },
    /// It stands on the lawn. Somebody can open or smash it.
    Lands,
    /// It is open, and its owner has not picked yet.
    Open,
}

impl Tools {
    /// Call it before each step, with the damage of both houses from 0 to 1, by Owner::index.
    pub fn tell_damage(&mut self, damage: [f32; 2]);
    /// None before it comes, after it was smashed, and after its owner has picked.
    pub fn gift(&self, owner: Owner) -> Option<&Gift>;
    /// Whether a help would do something for this side now.
    pub fn helps(&self, owner: Owner, help: Help) -> bool;
    /// Seconds for which nothing can break the house of this side.
    pub fn sheltered(&self, owner: Owner) -> f32;
    /// Whether the next call of this side is free. `price` is 0 then.
    pub fn calls_free(&self, owner: Owner) -> bool;
    /// `owner` has won: from now on their tools have no waits and their calls are free, and the
    /// other side does nothing more. Call `step` as before.
    pub fn triumph(&mut self, owner: Owner);
    /// Both now say whose thing it was, because the own side cannot smash its parcel.
    pub fn hit(&mut self, load: Load, owner: Owner, at: Vec3);
    pub fn went_off(&mut self, kind: BurstKind, owner: Owner, at: Vec3);
}
impl Gift { pub fn place(owner: Owner) -> Vec3; pub fn middle(&self) -> Vec3; }
impl Help { pub const ALL: [Help; 3]; }   // in the order of the keys 1 to 3

// In the Intent of the tools:  pub picks: Option<Help>
// What the use key offers:     Use::Open, with `Tools::work` as its progress from 0 to 1
// Models to draw:              Model::Gift, Model::GiftOpen, Model::Parachute
// For sound, hints, dust:
Event::Gift { owner: Owner, moment: GiftMoment, at: Vec3 }
pub enum GiftMoment { Comes, Lands, Opens, Smashed, Picked(Help), ShelterEnds }
```

- A hard thing of the other side also smashes a parcel when it flies or rolls through it. A flat throw goes through the box and lands behind it, and it would look wrong if nothing happened.
- `Gadget::hurry` ends the wait of one tool. `Help::Machines` calls it once for the machines. In the triumph it comes once a second for all tools of the winner, and their machines are then whole and full too. So each machine shoots about once in its wind-up plus a second, and the limit of moving bodies holds.
- In the triumph `Event::Blocked` and `Event::Sold` still come, with 0 coins. An open parcel that nobody has picked from is gone, so the keys 1 to 3 choose tools again.

- `wars_sim`: `Sim::shelter(owner, bool)`. While it is on, no hit, blast, fire, acid, water or digging takes anything from the house of this side, and its rooms do not fall.
- `wars_app`: `Fight::triumph() -> Option<f32>` has the seconds that are left of the last 15. `Fight::winner` names the winner from the moment of the win, and its seconds stay 0 until the 15 are over. `Fight::goes_on()` says whether tools still work: before anybody has won, and in the triumph. `Fight::coins` stands still from the win on, and so does `Fight::prize_share()`, the damage that the prize counts. `Intent::picks` of the app goes on to the tools.
- `wars_rival`: a wish to open the own parcel and one to smash the other one, and `Doing::GivingUp` for the white tea towel.

Two people of the scripts in `duel` use the parcel by the same code as the neighbour.

## 9. Contract of step 2

What is not marked **[T]** in section 5 is a choice of the game designer, and can change after somebody has played.

**When.** The move comes when the house of the neighbour has lost 35% for the first time. Planks can bring the damage back below that, and the move still comes. It never comes twice, not after a win or a loss, and not for the player.

**Warning.** 6 seconds for the first four neighbours, 3 seconds for the others. The neighbour stands in plain sight and does nothing else in this time. A warning does not begin while they lie on the ground, open their parcel or hold a machine. It waits for them.

**Delay.** Whoever is knocked over in the warning begins the whole warning again after they are up. This can happen twice at most, or a good player could stop each move with rocks alone.

**Stop.** The answer in the table ends the move at once and for good, also in the warning. For "knock them over" this counts only once the move has begun, because before that a hit delays it. What has already been thrown still flies.

**Strength.** A move that nobody stops takes 6 to 10 points of damage from an average house, measured with `duel`. It costs the neighbour no coins and leaves the waits of their tools alone. Everything that it throws or sends obeys the same rules as the tool itself, so every other defence works on it too.

Measured in 80 scripted fights with the houses of PR 140: gnomes 8.6 points, slingshot 3.2, second catapult 6.4, cannon 7.5, laser 9.0, goats 6.3, plane and crane 8.1, the copy 3.0. The dogs break nothing and steal two or three things. The repairs win back 5.7 points. Goats, laser, plane and crane end early once they have broken enough (`Special::enough`), because one more wall can bring a whole house down.

**The parts.**

- `wars_tools::Special` names the ten moves. `Tools::special(owner)` tells the state: `Warns { left, of }` or `Runs { left }`. `Event::Special { owner, special, moment, at }` has the moments `Warns`, `Delayed`, `Starts`, `Stopped` and `Ends`.
- `Tools` counts the time and does the work, so the page, the duel and the tests share it. It takes the damage from `Tools::tell_damage`, as the parcel does.
- `wars_rival` decides nothing about when. It only plays the warning (`Doing::Warning`) and what a person does in the move.
- The copy of the pest controller picks the tool of the player that has done the most damage to their house so far. It copies only what one of the other nine moves or a single use of that tool can do.
- The page shows the warning in the place of the attacks, with the name of the move, the seconds and the way to stop it.

## 10. Contract of step 3

What is not marked **[T]** in section 6 is a choice of the game designer.

**Which rooms.** Only rooms of the main house count, never a garage or shed beside it. Each house has exactly one room of each kind. Where the name is missing, the first of these that the house has takes its place:

| Kind | Names, best first |
|---|---|
| Kitchen | kitchen, galley |
| Living | living, lounge, salon, parlour, den, spinning |
| Bathroom | bathroom, washroom |
| Bedroom | bedroom, bunks |

**When.** The effect begins when the room falls for the first time (`RoomStatus::Fallen`) and lasts 60 seconds. It never comes back. Effects of different rooms run side by side. After a win nothing begins, and what runs ends, without an `Over`.

**What.**

- Kitchen and bathroom: a wait that begins in these 60 seconds is 1.25 times as long. A wait that already runs stays as it is. The kitchen counts for everything in the hand, rocks and animals too, and the bathroom for machines. Shields have no waits. The fixed waits after a hit stay as they are: a broken magnet or tennis machine, and a frying pan that somebody catches.
- Living room: a call that is made in these 60 seconds takes 10 seconds longer until the next one of the same kind can be made. The 10 seconds begin when whoever came has left. The tool then shows a usual wait, and a call is refused with `LineBusy`.
- Bathroom: the pipe also wets the walls around it at once, so they are soft for 12 seconds, as after a hit with the hose. It reaches 3 m from the middle of the room, which is as far as the corners of the largest one.
- Bedroom: whoever of this side falls in these 60 seconds lies there for 5 seconds. Family counts too.

The same rule holds for both sides, and for the machines and calls of a special move it does not count.

**The parts.**

- `wars_core::RoomKind { Kitchen, Living, Bathroom, Bedroom }` with `ALL` in the order of the signs.
- `wars_levels::House::key_room(kind) -> String`, the id of the room as in `House::rooms`, such as `cottage.s1.bathroom`. No `&str`, because these ids are put together. `Sim::key_rooms(houses)` has the same rooms as places in `Sim::rooms`. A test checks all ten houses and all stages of the own cottage.
- `Tools::lose_room(owner, kind, at)` from the page and the duel, `Tools::room_hurts(owner, kind) -> f32` with the seconds that are left, and `Event::Room { owner, kind, moment, at }` with `RoomMoment::{Lost, Over}`. The page and the duel look at the status of the rooms in each step, because a room that hits have taken apart piece by piece is lost without `Event::RoomFell`.
- `Sim::lie_for(owner, seconds)` sets how long a person of this side lies on the ground after the next hit. `Tools::down_for(owner)` says how long that is now, and `Rival::lie_for(seconds)` tells it to the people of the computer, who count their own time.
- `Fight::signs(owner) -> [RoomSign; 4]` for the display: `Whole`, `Cracks { left }`, `Hurts { left }` or `Lost`. `Fight::aims_at() -> Option<(Owner, RoomKind)>` is the room beside the aim. It follows the look through both gardens, so ask once for a picture. `Aim::room` of the simulation is new for that.
- `window.loseRoom(yours, kind)` lets a side feel a loss while the room still stands, for pictures. `kind` is the place in `RoomKind::ALL`.

Measured in 80 scripted fights: the player lost the kitchen in 1, the living room in 0, the bathroom in 17 and the bedroom in 23. The neighbours lost them in 8, 10, 28 and 48. Kitchen and living room are mostly on the ground floor and seldom fall before the fight is decided.

## 11. Contract of step 4

What is not marked **[T]** in section 7 is a choice of the game designer.

**How the later neighbours get close.** Neighbours five to ten hurry when they are behind, and take it easy when they are ahead (`Character::rest` and `Character::eases`). Both begin at any lead and are full at 30 points. Calls follow the same rule. They play by the player's rules in every other way: their aim, tools, waits and coins do not change. The first four never take it easy, because they seldom lead.

**What they bring now.**

| Neighbour | Changed | Why |
|---|---|---|
| Walter | Gnomes and a lawnmower instead of the hose | He spent all his coins on the water truck, which breaks little |
| Valentine | Fireworks and a laser instead of the magnet and the trampoline | Never throws rocks, so machines have to do the damage |
| Ron | A magnet instead of the laser | He won three of four fights |

`toughness` counts for both houses. It sets how long a fight is and hardly who wins it.

**The offer.** `HouseRecord::lost_in_a_row` counts the fights that were lost against one neighbour since the last win there. From two on, the result and the screen before the next fight show a switch. It is off until the player turns it on, and the next win takes it away. A fight that the player leaves does not count. A slower neighbour walks, runs, reacts and rests at a slower pace (`Character::slower`), and their tools need half as much time again (`SLOWER_TOOLS`). In 16 scripted fights each, the average player beats Ron 7 times, and 12 times once he is slower.

**Prizes.** They stay. Ten wins pay 13,900 coins with what is left of the damage, and everything in the shop costs 26,600. The bonus for more than 70% is small now, because the prize is fixed at the moment of the win.

**Measured**, 16 scripted fights of the average player against each neighbour:

| | Before step 4 (8 each) | Now | Goal |
|---|---|---|---|
| Wins against neighbours 1 to 4 | 32 of 32 | 64 of 64 | easy |
| 5 Kev, 6 Walter, 7 Marcel | 7, 8, 7 of 8 | 12, 14, 11 of 16 | harder and harder |
| 8 Bogdan, 9 Valentine, 10 Ron | 4, 8, 2 of 8 | 11, 10, 7 of 16 | about half against the last |
| The lead changes | 12 of 80 | 47 of 160 | 1 of 3 |
| Whoever leads at half time wins | 68 of 80 | 121 of 160 | 7 of 10 |

The lead never changes in the first four fights, because they stay easy. In fights five to ten it changes in 47 of 96, and the leader at half time wins 57 of 96. With 16 fights for each neighbour, two or three wins more or less are chance.
