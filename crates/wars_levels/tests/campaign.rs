use wars_core::RoomKind;
use wars_levels::{Campaign, Owner, Plot, campaign, problems};

fn load() -> Campaign {
    campaign().expect("the built-in data loads")
}

#[test]
fn every_house_is_sound() {
    assert_eq!(problems(&load()), Vec::<String>::new());
}

#[test]
fn both_houses_are_equal_and_face_each_other_across_the_fence() {
    let Campaign { rules, houses, .. } = load();
    for house in &houses {
        let plot = Plot::new([house, house], &rules);
        let [yours, theirs] = Owner::BOTH.map(|owner| plot.parts(owner, house, &rules));
        for (a, b) in yours.iter().zip(&theirs) {
            for axis in [0, 2] {
                assert!((a.min[axis] + b.max[axis]).abs() < 1e-3, "{}", a.id);
            }
            assert_eq!((a.min[1], a.max[1], &a.id), (b.min[1], b.max[1], &b.id));
        }
        // Footings and posts may stand out a little.
        let front = yours.iter().map(|p| p.min[2]).fold(f32::MAX, f32::min);
        assert!((front - plot.garden).abs() < 0.2, "{}: {front}", house.id);
        for part in &yours {
            assert!(part.max[0] < plot.half[0] - 3.0, "{}", part.id);
            assert!(part.max[2] < plot.half[1] - 3.0, "{}", part.id);
        }
    }
}

#[test]
fn every_house_has_one_room_of_each_kind_that_matters() {
    let Campaign { houses, own, .. } = load();
    let names = |house: &wars_levels::House| {
        RoomKind::ALL.map(|kind| {
            let id = house.key_room(kind);
            assert!(house.rooms().iter().any(|room| room.id == id), "{id}");
            let (block, name) = (house.main().id.as_str(), id.rsplit('.').next());
            assert_eq!(id.split('.').next(), Some(block), "never in an annex");
            name.unwrap_or_default().to_owned()
        })
    };
    let expected = [
        ["kitchen", "den", "bathroom", "bedroom"],
        ["kitchen", "living", "washroom", "bunks"],
        ["kitchen", "living", "bathroom", "bedroom"],
        ["kitchen", "lounge", "bathroom", "bedroom"],
        ["galley", "lounge", "bathroom", "bedroom"],
        ["kitchen", "salon", "bathroom", "bedroom"],
        ["kitchen", "parlour", "bathroom", "bedroom"],
        ["kitchen", "spinning", "bathroom", "bedroom"],
        ["kitchen", "living", "bathroom", "bedroom"],
        ["kitchen", "salon", "bathroom", "bedroom"],
    ];
    assert_eq!(houses.iter().map(names).collect::<Vec<_>>(), expected);
    for stage in &own {
        assert_eq!(names(stage), expected[2]);
    }
}

#[test]
fn houses_grow_on_the_way() {
    let campaign = load();
    let parts = |houses: &[wars_levels::House]| -> Vec<usize> {
        houses.iter().map(|h| h.blocks.len()).collect()
    };
    for all in [parts(&campaign.houses), parts(&campaign.own)] {
        assert_eq!(all[..3], [1, 1, 1], "the first houses are simple");
        assert!(all.is_sorted(), "{all:?}");
        assert_eq!(all[9], 4, "the last ones have three annexes");
    }
}
