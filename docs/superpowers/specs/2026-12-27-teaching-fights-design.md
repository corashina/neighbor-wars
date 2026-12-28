# Fewer tools, and three fights that teach

**Why.** With ten places there was hardly anything to choose, and a new player met everything at once: about twenty hint cards, most of them in the first five minutes. Tomasz confirmed on 27 December 2026: four places at the start and eight at the end, and the first three fights teach one thing each in three to four minutes.

## Places

| Wins | 0 | 1 | 3 | 5 | 7 |
| --- | --- | --- | --- | --- | --- |
| Tools you take along | 4 | 5 | 6 | 7 | 8 |
| Of these, machines at most | 2 | 2 | 3 | 3 | 4 |

Rocks, planks and the family need no place. Free play keeps every tool and five machines. A save with ten tools loses none: the cheapest ones, counted with their improvements, stay at home. The numbers are in `shop.json`.

## What each fight teaches

| Fight | Teaches | How |
| --- | --- | --- |
| 1, Gary | Throwing and stepping aside | He holds each rock up for a second and throws it in a high arc, closer to the player than before. He has only gnomes and a trampoline |
| 2, Norbert | Closing holes | His slingshot goes for the ground floor, where planks reach. No catapult |
| 3, Mr Nowak | Blocking | Three of his stones in a row come down at one place, and he lends you a trampoline for this fight |

`teaches` and `lends` are in `neighbours.json`. `Topic` decides which hint cards a fight may show: a card about a later topic waits for its fight, and one that the player missed can still come later. Cards about danger and about a tool in the hand come at any time. There are 20 kinds instead of 22: the two about the catapult and the two about the family are one each now, "Ouch" is gone, and stepping aside is new. The cards for stepping aside and for blocking stay until the player has done it.

A blow of more than 30 tonnes counts less in a weak house than before (`Collapse::holds`). Otherwise one piano took a quarter of the first house, and the fight was over before it taught anything.

## Prices

Fewer tools cost fewer coins, so the prizes of fights 5 to 10 are smaller. Until the eighth win, the coins do not pay for the best tools in every place with all improvements, so there is something to decide after each fight. Ten wins pay for about half of the shop.

## Report

"Copy my report" in the settings shows a short text and copies it: each fight with its length, its end, the damage and how often each tool was used, then the last errors. It is written in the browser during the fights. The game sends it nowhere.

## Still open

The strength of all ten neighbours is set once more when the special moves are in. The last fight is too hard until then.
