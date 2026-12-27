# Fun and balance: what the fights say, and what we changed

Tomasz asked on 2026-12-27 for a senior gameplay engineer with a popular skill from GitHub, for an analysis of the whole game, and for changes that make it more fun. The role is `.claude/agents/senior-gameplay.md`.

The fights below are played by a script, not by a person. It shows what pays and what does not. It cannot show what is fun.

## How we looked at it

Game theory asks what each player can choose, and what each choice pays. A game is boring when one choice is always best, or when all choices pay the same. So we played the same fights again and again with one habit changed: no rocks, only rocks, never repair, always repair, never step aside, aim at one corner, aim anywhere, and each tool alone.

## What we found

| Question | Answer |
|---|---|
| Does one tool beat all others? | No. Alone, no tool wins at the sixth house. The laser comes closest with 2 of 8 |
| Do tools need each other? | Yes. Rocks alone break 0.4% of that house. After a bowling ball they break 20%, because they fall into cracks |
| Does it matter how you play? | Hardly. With ten tools the player wins 10 to 12 of 12 with every habit, except with rocks only |
| Does repairing pay? | No. It cost time and won nothing back. Who never repaired won just as often, and sooner |
| Does aiming at one place pay? | No more than aiming anywhere |
| Are the improvements in the shop worth it? | Two are not. The catapult asked 1,800 coins for a wait that is a quarter shorter. The first one for the plane cost 300 coins and did nothing, because only coins limit calls |
| Why are fights one-sided? | The player brings ten tools, the neighbour five to seven. With four tools each fight is close already |
| Is there dead time? | About 40 seconds in each fight in which neither house loses more than 1% |

Phones earn too little for their first call when they are all that you bring. That is a trap for a new player, but the first shop has better tools beside them, so we left it.

## What we changed

1. **Planks win back half of the damage of a hole**, once at each place and only as long as they hold. So you choose between an attack now and a house that lasts longer. A fallen room stays lost.
2. **Combos.** A second, different tool at the same place within 10 seconds pays 10 coins, a third 15, each one after that 25, at most 100 in a fight. So it pays to plan: open a wall, then send something through the hole. A rock can go on with a combo but not begin one. The neighbour has the same rule.
3. **Fair improvements.** The three for the catapult cost 520 coins together. The ones for the plane make calls 15% and 30% cheaper. A check now refuses a shorter wait for a call.

## Before and after

16 fights each, average scripted player, the same seeds. Differences of two or three wins are chance.

| | Before | After |
|---|---|---|
| House 3: won, middle length | 16, 274 s | 16, 242 s |
| House 7: won, middle length | 14, 315 s | 16, 309 s |
| House 10: won, middle length | 9, 343 s | 6, 381 s |
| House 10: the lead changes | 31% of fights | 50% |
| House 10: who leads at half time wins | 69% | 50% |
| Combos in a fight, without any plan | none | 6 to 8 |

House 7 with planks against without any: the player's house loses 3.4% a minute instead of 7.0%, and 16 fights are won instead of 13. Before, it was 3.9% against 6.1%, and 22 of 24 were won both ways.

## What we left alone

- Comebacks, special moves, rooms that matter, harder neighbours and the last 15 seconds belong to the plan that Tomasz confirmed on 2026-12-27. Fights at houses 3 and 7 stay one-sided until that is built.
- The water truck and the moles take about 23% of a house in one visit when nobody stops them. In real fights the neighbour props the rooms up, and they win no more than other calls.

## What a person should watch for

- Do you repair because it is worth it, or because the card says so?
- Do you try for a combo after you have seen the first one? Or does the message come so often that you stop reading it?
- Do planks make a fight feel longer without making it better?
