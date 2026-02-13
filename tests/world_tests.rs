use project::tile::TileKind;
use project::world::{World, WorldObject};
use rand::{rngs::StdRng, SeedableRng};

fn run_generation_pipeline(seed: u64, width: usize, height: usize) -> World {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut world = World::new(width, height, TileKind::Grass);
    let options = [TileKind::Grass, TileKind::Water];
    let spawn_weights = [10, 2];

    if !world.generate_wfc_map(&options, &spawn_weights, &mut rng) {
        let _ = world.generate_random_map(&options, &spawn_weights, &mut rng);
    }
    world.shape_water_lakes(
        TileKind::Water,
        TileKind::Grass,
        TileKind::ForestGround,
        3,
    );
    let road_count = usize::max(2, (width + height) / 30);
    let _ = world.carve_multiple_road_paths(
        TileKind::Road,
        TileKind::Grass,
        TileKind::Water,
        road_count,
        &mut rng,
    );
    let _ = world.plant_trees(
        3,
        2,
        TileKind::ForestGround,
        TileKind::Grass,
        TileKind::Water,
        TileKind::Road,
        0.12,
        0.18,
        &mut rng,
    );
    world
}

fn count_8_neighbors_of_kind(world: &World, x: usize, y: usize, target: TileKind) -> usize {
    if world.width == 0 || world.height == 0 {
        return 0;
    }

    let x_start = x.saturating_sub(1);
    let y_start = y.saturating_sub(1);
    let x_end = usize::min(x + 1, world.width - 1);
    let y_end = usize::min(y + 1, world.height - 1);
    let mut count = 0;

    for ny in y_start..=y_end {
        for nx in x_start..=x_end {
            if nx == x && ny == y {
                continue;
            }
            if world.tile_at(nx, ny) == target {
                count += 1;
            }
        }
    }

    count
}

#[test]
fn new_world_has_expected_flat_storage_sizes() {
    let world = World::new(17, 23, TileKind::Grass);
    let expected = 17 * 23;
    assert_eq!(world.tiles.len(), expected);
    assert_eq!(world.objects.len(), expected);
}

#[test]
fn random_map_only_uses_given_options() {
    let mut world = World::new(20, 20, TileKind::Grass);
    let mut rng = StdRng::seed_from_u64(7);
    let options = [TileKind::Grass, TileKind::Water];
    let spawn_weights = [10, 2];

    assert!(world.generate_random_map(&options, &spawn_weights, &mut rng));
    assert!(world
        .tiles
        .iter()
        .all(|kind| *kind == TileKind::Grass || *kind == TileKind::Water));
}

#[test]
fn generation_is_deterministic_for_same_seed() {
    let a = run_generation_pipeline(42, 40, 40);
    let b = run_generation_pipeline(42, 40, 40);

    assert_eq!(a.tiles, b.tiles);
    assert_eq!(a.objects, b.objects);
}

#[test]
fn trees_are_not_placed_adjacent_to_water_or_roads() {
    let mut world = World::new(8, 8, TileKind::Grass);
    let water_idx = world.idx(2, 2);
    let road_idx = world.idx(5, 5);
    world.tiles[water_idx] = TileKind::Water;
    world.tiles[road_idx] = TileKind::Road;

    let mut rng = StdRng::seed_from_u64(123);
    let _ = world.plant_trees(
        2,
        2,
        TileKind::ForestGround,
        TileKind::Grass,
        TileKind::Water,
        TileKind::Road,
        1.0,
        1.0,
        &mut rng,
    );

    for y in 0..world.height {
        for x in 0..world.width {
            let idx = world.idx(x, y);
            if let Some(object) = world.objects[idx] {
                match object {
                    WorldObject::Tree(_) => assert_eq!(world.tiles[idx], TileKind::ForestGround),
                    WorldObject::Bush(_) => assert_eq!(world.tiles[idx], TileKind::Grass),
                }
                assert_eq!(count_8_neighbors_of_kind(&world, x, y, TileKind::Water), 0);
                assert_eq!(count_8_neighbors_of_kind(&world, x, y, TileKind::Road), 0);
            }
        }
    }
}
