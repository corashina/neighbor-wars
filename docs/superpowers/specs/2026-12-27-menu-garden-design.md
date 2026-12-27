# The menus stand in the garden

**Why.** The flat menus looked cheap beside the game. Tomasz asked for menus and a shop that look like the rest of the game, with more work in them and no signs of AI. From five designs they chose "The garden" on 27 December 2026.

**Idea.** Every menu is a place in the street. A picture that the game draws of its own models fills the screen. What you press is a painted board with nails, and what you read hangs on a board or a paper tag.

| Screen | Picture | On it |
| --- | --- | --- |
| Start | The whole street in front of Sandra's house, with the name of the game nailed together from planks | Three boards |
| Pick a house | The neighbour at home with their favourite tool, or in front of the rubble once you have won | A fence of ten pickets, one for each neighbour. Locked ones are dark, beaten ones are grey and their picket is broken |
| Get ready | The same house behind your own fence, and you from behind | Your tools stand on the lawn. The rest is on shelves |
| Shop | Grandpa's garden sale | Shelves with price tags, and the chosen tool in large beside Grandpa |
| Settings | The street, out of focus | Paper sheets |
| Result | The winner beside what is left of the other house | One large board |

**Rules**

- Red is the one button that leads on. Cream boards are the others, the dark one leads back. Yellow is what you have chosen.
- Passion One for names and buttons, Signika for everything else.
- No glow, no tint over a picture, no slanted boxes. Shadows are short, as from the sun.
- Colours and fonts are at the top of `ui.css`, the frame of the menus in `garden.css`, tools and shop in `goods.css`.
- A window that is small, or has large text, loses the people first, then scrolls. The button that leads on stays in sight. This holds down to 320 x 180.
- A browser without AVIF shows plain boards with the same words.

**What else was possible**

- *Draw the scenes live behind the menus.* They could move, but a PC without a graphics card would work hard in every menu, and the first menu would wait for the houses.
- *Pictures, drawn once by the game.* Chosen. They cost about 1.1 MB of download and nothing while you look at them. After a change to a model, `cargo xtask pictures` draws them again.

The display during a fight and its tool window keep their calm look.
