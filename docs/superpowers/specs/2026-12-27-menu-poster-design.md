# Menus like a fighting-game poster

Status: approved by Tomasz on 27 December 2026, 16:10 Warsaw. Written on 27 December 2026.

Marks:
- **[T]** Tomasz decided or asked for it.
- **[C]** Claude chose it. Tomasz can change it.

## 1. What we want and why

The menus are flat, and Tomasz finds that they look cheap. The starting screen, "Pick a house to flatten" and "Get ready" should look like the menus of a real AAA game: detailed, colourful, breathtaking, and made from pictures of the game itself **[T]**. Of three styles Tomasz picked the fighting-game poster **[T]**.

**Goals**
- The first look says what the game is: two neighbours at war.
- Every house, neighbour and tool on a menu looks as it does in a fight.
- The menus stay as fast as today on a PC without a graphics card.

**Not goals**
- The display during a fight. It keeps its thin bars, its colours and its simple signs for tools. The window with all tools that opens during a fight belongs to it and stays too **[C]**.
- New rules, prices or tools. Touch and gamepad.

**It has failed if**
- A menu starts later or moves less smoothly than today.
- Text is hard to read on a picture.
- A player finds the way into a fight slower than today.

## 2. Approaches

**The style**

![Three styles](2026-12-27-menu-poster/three-styles.jpg)

| Style | Good | Bad |
|---|---|---|
| Live garden scene | The menu is the real garden | The picture behind the text changes with each house |
| **Fighting-game poster (picked by Tomasz)** | The fight between two people is clear at first sight | Other colours and shapes than the display in a fight |
| Toy model street | All ten houses at once | Small neighbours, three places to build |

**Where the pictures come from**

| Way | Good | Bad |
|---|---|---|
| The game draws them while a menu is open | No extra download. People could move | Ten houses take several seconds to build, and longer on a slow PC. The next fight could not get ready at the same time |
| **The game draws them once, on our computer, and they come with the download (advice)** | Best quality. A menu costs almost nothing to show | About 1,100 KB more download. After a change to a house, a person or a tool somebody has to run one command |
| Only people and tools are drawn while the game runs | About 700 KB less download | Two ways to do one thing. On a slow PC the poster is empty for the first seconds |

The second way changes one rule of the project. `ART_DIRECTION.md` says that nothing comes from image files. The new rule: **models and surfaces never come from image files, and pictures on menus are made by the game itself with one command.** Nobody paints or edits them by hand **[C]**.

## 3. The screens

Sizes are in `em`, which is 20 px at 1920x1080.

![Starting screen and house picking](2026-12-27-menu-poster/start-and-houses.jpg)

**Starting screen**
- The screen is cut by a slanted white line. Your side is orange with your house, the other side is blue with the house of the next neighbour.
- You stand at the left with a rock. The next neighbour of the street stands at the right. After ten wins it is the last neighbour **[C]**.
- The buttons keep their names and their order. "Pick a house" is large and yellow and names the next neighbour and house. The lines under "Free play" and "Settings" stay as a description for screen readers only **[C]**.

**Pick a house**
- Ten slanted strips, one for each house, with the neighbour in front. One strip is open: it is wide, and has the name, the house, the hint, the prize and the button "Get ready".
- At first the next house of the street is open. Clicking another strip opens it. Left and right arrow keys do the same, and Enter goes to "Get ready". Enter again presses it.
- This is one press more than today for a house that is not the next one, and the same for the next one **[C]**.
- After a fight that you won, the next house is open. After a loss, or when you left, the same house is open again. Coming back from "Get ready", the strip is as you left it **[C]**.
- A flattened house lies in ruins and has a flag. Open, its strip says "Flattened" in place of the prize, and you can fight there again as today. A house where you lost shows your best result, as today.
- A locked house is dark with a lock and can't be opened, as today.
- In free play no strip is locked, and prizes do not show.
- While a strip is open for 0.3 s, its fight starts to get ready behind the menu, as "Get ready" does today **[C]**.

![Get ready with a few tools and with all](2026-12-27-menu-poster/get-ready.jpg)

**Get ready**
- You and the neighbour face each other with "VS" between you. Your name and house are at the left, theirs with the hint at the right. What the neighbour loves stands beside them as a picture and as a line of text under the hint.
- The chosen tool is on the card in the middle, with everything that the card says today. Long text scrolls inside the card, and its button stays.
- The row at the bottom holds the ten places, then Grandpa and Son, then "Start the fight" with the prize. With family, the places get narrower **[C]**.
- "Still at home" has two forms **[C]**. Up to eight tools stand as large tiles with names at the left. More than eight stand as small tiles without names over the whole width, in two rows. That is enough for all 27. The card, a tooltip and the screen reader say the name.
- In free play the choice of the sky stands under your name, as a row of small slanted pictures. The large sky picture behind both houses does not change with it.
- A new player without tools reads on the card what to do, as today. While they can pay for a first tool, "Choose your tools" is the yellow button and "Start the fight" the dark one beside it, also as today.

![Shop](2026-12-27-menu-poster/shop.jpg)

**Shop and the other menus**
- The shop gets the same tiles and the same card, because it shares them with "Get ready" today. Ten tiles in a row show all 39 goods without scrolling at 1920x1080 and 1366x768. Prices, locks, improvements and the order stay **[C]**.
- Settings, pause, questions and the sign while a fight loads get the colours, the letters and the button shapes. Their content stays **[C]**.
- The result shows the winner beside the loser's house in ruins. Both bars stand below, with the name of each house, and then the bill as today. Your house in ruins is the picture of the pensioner's, because both are the same brick cottage **[C]**.

## 4. The look

| Part | Rule |
|---|---|
| Large letters | Anton: names, titles and main buttons. Never under 22 px |
| Other text | Archivo, weights 500 to 800 |
| Shapes | Slanted by 7 to 10 degrees. Text itself is never slanted, except on buttons |
| Main action | Yellow with dark letters. One on each screen |
| Other buttons | Dark violet with a white line |
| Tool tiles | Orange for attack, blue for defence, green for support, always with the sign, so colour never says it alone |
| Chosen | Yellow frame with a glow |
| Text on a picture | Always over a tint or a dark ground, with a contrast of at least 4.5 to 1. Large letters 3 to 1 |

Both fonts are free (SIL Open Font License), and come with the game. Their licences go beside them. A sign that they lack, such as a Polish letter on a key, comes from the system's font.

**Movement [C]**
- When a screen opens, the people slide in from their sides and "VS" drops in, within 0.35 s. Buttons work at once.
- A strip opens within 0.2 s.
- A tile lifts a little under the mouse.
- Nothing moves while the player does nothing. That keeps slow PCs free to get the fight ready.
- Everything moves by CSS transforms only. A screen that is only redrawn does not play its entrance again.
- With "reduce shake" in the settings, or the same wish in the system, nothing slides.

**Small windows and large text**
- At 1366x768 everything fits without scrolling.
- Under 60 em of width the strips keep a readable width and scroll sideways. The open strip is always in view.
- Under 60 em "Get ready" shows no large people. Names, card and tiles stand below each other and scroll, and "Start the fight" stays in view.
- Check each screen at 1920x1080, 1366x768 and 640x360, and with 200% text.

## 5. The pictures

`cargo xtask pictures` builds a small page of the art viewer, opens it in Chromium without a window, and saves what it draws into `crates/wars_app/web/pictures`. The files are in git. A person runs it after a change to a house, a person or a tool, looks at the result, and commits it.

| Pictures | Number | Size in pixels | Download, measured on trial pictures |
|---|---|---|---|
| Houses with their sky, without people | 11 (ten and yours) | 640 x 720 | 240 KB |
| Houses in ruins | 10 | 400 x 720 | 150 KB |
| People, cut out | 12 (ten neighbours and you in two poses) | 900 high | 385 KB |
| Tools and family, cut out | 40 | 256 x 256 | 330 KB |
| Two fonts, Latin letters only | 2 | | 42 KB |
| **Together** | | | **about 1,150 KB** |

- The game is 1,642 KB today, so all together is about 2,790 KB of the 3,000 KB that are allowed. The limit does not change. Pictures and fonts get a limit of their own inside it: 1,150 KB **[C]**. If they get larger, the pictures of ruins shrink first.
- A full screen at 1920x1080 shows some of them larger than they are: a person on the starting screen by a third, a tool on the shop card by a quarter. The houses are larger still, but they lie behind a colour and look out of focus on purpose. Before the command makes all pictures, two of each kind are judged at full size. If one looks soft, it gets more pixels and the ruins get fewer **[C]**.
- The format is AVIF. It needs a third less than WebP. Chrome, Edge, Firefox and Safari 16.4 or newer show it. Without it a player sees the colours and all text, and the old signs for tools **[C]**.
- The first picture of the game never waits for them. The starting screen loads its four pictures first. All others load after that, one after another, so that the next screen has them.
- Until a picture is there, its place has its colour. Nothing on the screen moves when it arrives.
- The picture file of a tool has the id of the tool as its name. A test in Rust checks that each tool, neighbour and house has its picture, so a new tool can't be forgotten.
- What only these pictures need, such as a clear background around a person, is behind a Cargo feature, so the game does not get larger. The program that writes AVIF is not part of the workspace, so checks on GitHub do not get slower.

## 6. The parts

| Part | Change |
|---|---|
| `xtask`, `wars_art_viewer`, `wars_render` | The new command, the page that poses houses, people and tools, and the clear background |
| `wars_ui/src/screens.rs` | Which strip is open, a command that opens one, and the way back to it from "Get ready". Rules without a browser, with tests |
| `wars_ui/src/dom` | The three screens and then the others. `goods.rs` stays the one place for tiles and cards. The window with all tools during a fight gets its own simple tile, because it no longer looks like the menus. Colours, shapes and letters are variables at the top of `ui.css`. The display in a fight keeps its own |
| `wars_app/src/menus.rs`, `page.rs` | The open strip counts as the house that the player looks at |
| `tests/web` | The way into a fight has one button more. Limit for the pictures |

## 7. Steps

1. **Pictures.** The command, all pictures and both fonts. You get a page with all of them.
2. **The three screens.** You can play it, on a test page of its own.
3. **Shop and all other menus.**

All three come as one pull request, because the shop and "Get ready" share their tiles. You try it after step 2 and again at the end. It goes into `main` only on your word **[C]**.

## 8. How we know that it works

- All checks from the `README.md`, with no limit raised.
- Time to the first picture and to the start of a fight, before and after, on the same computer.
- Pictures of every screen at the sizes above, looked at one by one.
- The whole way from the starting screen into a fight and back with the keyboard only.
- Firefox and WebKit show the pictures.
