//! The report that a tester copies and sends: plain text, short enough for a message.

use wars_gear::diary::{Diary, End, Fought};
use wars_gear::{Progress, Shop};

use super::{GAME, ROCKS};
use crate::screens::HouseCard;
use crate::street;

/// Under the text, once it is copied.
pub const COPIED: &str = "It is copied. Paste it into a message to whoever asked you to play. The game sends nothing itself.";
/// The same where the browser does not let the game copy.
pub const COPY_IT: &str = "Press Ctrl and C to copy it. Then paste it into a message to whoever asked \
     you to play. The game sends nothing itself.";

/// The whole report. `errors` has one error in each line.
pub fn report(
    diary: &Diary,
    errors: &str,
    houses: &[HouseCard],
    progress: &Progress,
    shop: &Shop,
) -> String {
    let mut lines = vec![format!("{GAME}, my report")];
    lines.push(match street::next(houses, progress) {
        Some(next) => {
            let who = houses.get(next).map_or("", |house| &house.who);
            format!("Next neighbour: {who}, {} of {}", next + 1, houses.len())
        }
        None => super::ALL_FLAT.to_owned(),
    });
    lines.push(format!("Coins: {}", progress.money));
    lines.push(String::new());
    if diary.fights.is_empty() {
        lines.push("No fights yet".to_owned());
    }
    for (number, one) in diary.fights.iter().enumerate() {
        let who = houses.iter().find(|house| house.id == one.house);
        let who = who.map_or(one.house.as_str(), |house| &house.who);
        lines.push(format!("{}. {who}{}", number + 1, fight(one)));
        lines.push(format!("   {}", tools(one, shop)));
    }
    lines.push(String::new());
    if errors.is_empty() {
        lines.push("Errors: none".to_owned());
    } else {
        lines.push("Errors:".to_owned());
        lines.extend(errors.lines().map(str::to_owned));
    }
    lines.join("\n")
}

fn fight(one: &Fought) -> String {
    let free = match one {
        Fought { free: true, .. } => " (free play)",
        Fought { slower: true, .. } => " (slower)",
        _ => "",
    };
    let end = match one.end {
        End::None => "still fighting",
        End::Won => "won",
        End::Lost => "lost",
        End::Left => "left",
        End::Closed => "closed the page",
    };
    let time = format!("{}:{:02}", one.seconds / 60, one.seconds % 60);
    let [yours, theirs] = one.down;
    format!("{free}: {end} after {time}, their house {theirs}% down, mine {yours}%")
}

fn tools(one: &Fought, shop: &Shop) -> String {
    let mut used = vec![format!("{ROCKS} {}", one.rocks)];
    used.extend(one.tools.iter().map(|(id, times)| {
        let name = shop.goods(id).map_or(id.as_str(), |goods| &goods.name);
        format!("{name} {times}")
    }));
    used.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_says_how_each_fight_went_and_where_the_player_is() {
        let campaign = wars_levels::campaign().expect("the levels load");
        let shop = Shop::new(&campaign, |_| true);
        let card = |id: &str, who: &str| HouseCard {
            id: id.to_owned(),
            who: who.to_owned(),
            ..HouseCard::default()
        };
        let houses = [card("a", "Gary"), card("b", "Norbert")];
        let diary = Diary {
            fights: vec![Fought {
                house: "a".to_owned(),
                seconds: 185,
                end: End::Lost,
                down: [70, 41],
                tools: [("catapult".to_owned(), 4)].into(),
                rocks: 22,
                ..Fought::default()
            }],
        };
        let text = report(&diary, "", &houses, &Progress::new(60), &shop);
        assert_eq!(
            text,
            "Neighbor Wars, my report\n\
             Next neighbour: Gary, 1 of 2\n\
             Coins: 60\n\
             \n\
             1. Gary: lost after 3:05, their house 41% down, mine 70%\n   \
             Rocks 22, Catapult 4\n\
             \n\
             Errors: none"
        );
    }
}
