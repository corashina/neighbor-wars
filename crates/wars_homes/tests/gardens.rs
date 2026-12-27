//! Builds everything on the lawn of each fight: both gardens and the fence between them.

use glam::Vec2;
use wars_art::garden::{Between, Surroundings, surroundings};
use wars_levels::{Campaign, House, Owner, Plot};

fn garden(campaign: &Campaign, theirs: &House) -> Surroundings {
    let own = campaign.houses.iter().find(|h| h.id == "brick_cottage");
    let houses = [own.expect("your own house"), theirs];
    let plot = Plot::new(houses, &campaign.rules);
    let homes = houses.map(wars_homes::home);
    let lots = Owner::BOTH.map(|owner| {
        let i = owner.index();
        wars_homes::lot(&homes[i], houses[i], &plot, owner)
    });
    surroundings(plot.half.into(), &lots, plot.fence_height)
}

#[test]
fn gardens_stay_cheap() {
    let campaign = wars_levels::campaign().expect("the levels load");
    for house in &campaign.houses {
        let count = garden(&campaign, house).mesh.triangle_count();
        println!("{:14} {count:6} triangles", house.id);
        assert!(count < 45_000, "{}: {count}", house.id);
    }
}

#[test]
fn every_neighbour_has_a_fence_of_their_own() {
    let campaign = wars_levels::campaign().expect("the levels load");
    let mut seen: Vec<Between> = Vec::new();
    for house in &campaign.houses {
        let between = wars_homes::home(house).grounds.between;
        assert!(!seen.contains(&between), "{} has {between:?} too", house.id);
        seen.push(between);
        // Each length has its own number, so that it can sink alone, and all of it is near its foot.
        let all = garden(&campaign, house);
        let mut lengths = 0;
        for (number, foot) in all.feet.iter().enumerate() {
            let fence = foot.y == 0.0;
            lengths += usize::from(fence);
            let own = all.mesh.vertices.iter().filter(|v| {
                fence && usize::from(v.info[1]) + usize::from(v.info[3]) * 256 == number
            });
            for v in own {
                let away = (Vec2::new(v.pos[0], v.pos[2]) - *foot).abs();
                let near = away.x < 1.6 && away.y < 0.7;
                assert!(near, "{}: {away} from {foot}", house.id);
            }
        }
        assert!(lengths > 6, "{}: {lengths} lengths", house.id);
    }
}
