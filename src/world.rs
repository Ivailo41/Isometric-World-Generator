use std::cmp::Reverse;
use crate::tile::TileKind;
use rand::{seq::SliceRandom, Rng};
use std::collections::{BinaryHeap, VecDeque};

const MAX_WFC_RETRIES: usize = 32;
const ROAD_ATTEMPT_FACTOR: usize = 12;
const MIN_ROAD_ATTEMPTS: usize = 24;
type Coord = (usize, usize);
type EntropyEntry = Reverse<(usize, u64, usize, usize)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldObject {
    Tree(usize),
    Bush(usize),
}

#[derive(Clone)]
pub struct World {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<TileKind>,
    pub objects: Vec<Option<WorldObject>>,
}

impl World {
    pub fn new(width: usize, height: usize, default_tile: TileKind) -> Self {
        let cell_count = width.saturating_mul(height); //avoid overflow
        let tiles = vec![default_tile; cell_count];
        let objects = vec![None; cell_count];
        
        Self {
            width,
            height,
            tiles,
            objects,
        }
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[inline]
    pub fn tile_at(&self, x: usize, y: usize) -> TileKind {
        self.tiles[self.idx(x, y)]
    }

    #[inline]
    pub fn object_at(&self, x: usize, y: usize) -> Option<WorldObject> {
        self.objects[self.idx(x, y)]
    }

    pub fn generate_random_map<R: Rng>(
        &mut self,
        options: &[TileKind],
        spawn_weights: &[u32],
        rng: &mut R,
    ) -> bool {
        if options.is_empty() {
            return false;
        }
        let all_candidates: Vec<usize> = (0..options.len()).collect();

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.idx(x, y);
                let chosen = Self::choose_weighted_candidate(&all_candidates, spawn_weights, rng);
                self.tiles[idx] = options[chosen];
            }
        }

        true
    }

    pub fn generate_wfc_map<R: Rng>(
        &mut self,
        options: &[TileKind],
        spawn_weights: &[u32],
        rng: &mut R,
    ) -> bool {
        if options.is_empty() {
            return false;
        }

        for _ in 0..MAX_WFC_RETRIES {
            if self.try_generate_wfc_map(options, spawn_weights, rng) {
                return true;
            }
        }

        false
    }

    pub fn shape_water_lakes(
        &mut self,
        water_kind: TileKind,
        grass_kind: TileKind,
        forest_kind: TileKind,
        iterations: usize,
    ) {
        for _ in 0..iterations {
            let mut next = self.tiles.clone();
            let water_neighbors = self.compute_8_neighbor_counts(water_kind);
            let forest_neighbors = self.compute_8_neighbor_counts(forest_kind);

            for y in 0..self.height {
                for x in 0..self.width {
                    let idx = self.idx(x, y);
                    let current = self.tiles[idx];
                    let water_neighbor_count = water_neighbors[idx] as usize;

                    if current == water_kind {
                        if water_neighbor_count < 2 {
                            next[idx] = grass_kind;
                        }
                    } else if current == grass_kind && water_neighbor_count >= 4 && forest_neighbors[idx] == 0 {
                        next[idx] = water_kind;
                    }
                }
            }

            self.tiles = next;
        }
    }

    pub fn carve_multiple_road_paths<R: Rng>(
        &mut self,
        road_kind: TileKind,
        grass_kind: TileKind,
        water_kind: TileKind,
        path_count: usize,
        rng: &mut R,
    ) -> usize {
        if self.width < 2 || self.height < 1 || path_count == 0 {
            return 0;
        }

        let mut carved = 0;
        let max_attempts = usize::max(path_count * ROAD_ATTEMPT_FACTOR, MIN_ROAD_ATTEMPTS);

        for _ in 0..max_attempts {
            if carved >= path_count {
                break;
            }

            let horizontal = rng.gen_bool(0.5);

            //Get start and end point of the path
            let (start, end) = if horizontal {
                (
                    (0, rng.gen_range(0..self.height)),
                    (self.width - 1, rng.gen_range(0..self.height)),
                )
            } else {
                (
                    (rng.gen_range(0..self.width), 0),
                    (rng.gen_range(0..self.width), self.height - 1),
                )
            };

            if let Some(path) = self.find_path_avoiding_tile_kind(start, end, water_kind, rng) {
                let start_idx = self.idx(start.0, start.1);
                let end_idx = self.idx(end.0, end.1);
                self.tiles[start_idx] = grass_kind;
                self.tiles[end_idx] = grass_kind;

                for (x, y) in path {
                    let idx = self.idx(x, y);
                    self.tiles[idx] = road_kind;
                }
                carved += 1;
            }
        }

        carved
    }

    pub fn grow_forest_patches<R: Rng>(
        &mut self,
        grass_kind: TileKind,
        forest_kind: TileKind,
        water_kind: TileKind,
        seed_chance: f32,
        spread_chance: f32,
        decay_per_step: f32,
        max_steps: u32,
        rng: &mut R,
    ) {
        if self.width == 0 || self.height == 0 || max_steps == 0 {
            return;
        }

        let seed_chance = seed_chance.clamp(0.0, 1.0) as f64;
        let spread_chance = spread_chance.clamp(0.0, 1.0);
        let decay_per_step = decay_per_step.clamp(0.0, 1.0);

        let mut queue: VecDeque<(usize, usize, f32, u32)> = VecDeque::new();

        // Finding tiles to seed forest growth
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.idx(x, y);
                if self.tiles[idx] != grass_kind && self.tiles[idx] != forest_kind {
                    continue;
                }
                if self.count_kind_in_8_neighbors(x, y, water_kind) > 0 {
                    continue;
                }

                if rng.gen_bool(seed_chance) {
                    self.tiles[idx] = forest_kind;
                    queue.push_back((x, y, spread_chance, 0));
                }
            }
        }

        while let Some((x, y, chance, step)) = queue.pop_front() {
            if step >= max_steps || chance <= 0.0 {
                continue;
            }

            let (neighbors, count) = self.cardinal_neighbors(x, y);
            for &(nx, ny) in &neighbors[..count] {

                let nidx = self.idx(nx, ny);

                if self.tiles[nidx] != grass_kind {
                    continue;
                }

                if self.count_kind_in_8_neighbors(nx, ny, water_kind) > 0 {
                    continue;
                }

                if rng.gen_bool(chance as f64) {
                    self.tiles[nidx] = forest_kind;
                    let next_chance = (chance - decay_per_step).max(0.0);
                    queue.push_back((nx, ny, next_chance, step + 1));
                }
            }
        }
    }

    pub fn plant_trees<R: Rng>(
        &mut self,
        tree_variant_count: usize,
        bush_variant_count: usize,
        forest_kind: TileKind,
        grass_kind: TileKind,
        water_kind: TileKind,
        road_kind: TileKind,
        tree_density: f32,
        bush_density: f32,
        rng: &mut R,
    ) -> (usize, usize) {
        if self.width == 0 || self.height == 0 {
            return (0, 0);
        }

        let mut planted_trees = 0;
        let mut planted_bushes = 0;

        let tree_chance = tree_density.clamp(0.0, 1.0) as f64;
        let bush_chance = bush_density.clamp(0.0, 1.0) as f64;

        self.objects.fill(None);

        // Compute the neigbors count for each tile of given kind
        let water_neighbors = self.compute_8_neighbor_counts(water_kind);
        let road_neighbors = self.compute_8_neighbor_counts(road_kind);

        for y in 0..self.height {
            for x in 0..self.width {

                let idx = self.idx(x, y);
                if self.tiles[idx] != grass_kind && self.tiles[idx] != forest_kind {
                    continue;
                }

                let adjacent_water = water_neighbors[idx] > 0;
                let adjacent_road = road_neighbors[idx] > 0;

                if adjacent_water || adjacent_road {
                    continue;
                }

                if self.tiles[idx] == forest_kind
                    && tree_variant_count > 0
                    && rng.gen_bool(tree_chance)
                {
                    self.objects[idx] = Some(WorldObject::Tree(rng.gen_range(0..tree_variant_count)));
                    planted_trees += 1;
                } else if self.tiles[idx] == grass_kind
                    && bush_variant_count > 0
                    && rng.gen_bool(bush_chance)
                {
                    self.objects[idx] = Some(WorldObject::Bush(rng.gen_range(0..bush_variant_count)));
                    planted_bushes += 1;
                }
            }
        }

        (planted_trees, planted_bushes)
    }

    fn try_generate_wfc_map<R: Rng>(
        &mut self,
        options: &[TileKind],
        spawn_weights: &[u32],
        rng: &mut R,
    ) -> bool {
        let mut wave = vec![vec![(0..options.len()).collect::<Vec<usize>>(); self.width]; self.height];
        let mut queue = VecDeque::new();
        let mut frontier = BinaryHeap::new();

        for y in 0..self.height {
            for x in 0..self.width {
                let entropy = wave[y][x].len();
                if entropy > 1 {
                    Self::push_entropy_candidate(&mut frontier, x, y, entropy, rng);
                }
            }
        }

        loop {
            let Some((x, y)) = Self::pop_next_uncollapsed_cell(&mut frontier, &wave) else {
                break;
            };

            let choice = Self::choose_weighted_candidate(&wave[y][x], spawn_weights, rng);
            wave[y][x] = vec![choice];
            queue.push_back((x, y));

            if !self.propagate_constraints(&mut wave, options, &mut queue, &mut frontier, rng) {
                return false;
            }
        }

        self.finalize_wave(wave, options, spawn_weights, rng)
    }

    fn kinds_compatible(a: TileKind, b: TileKind) -> bool {
        Self::kind_allows(a, b) && Self::kind_allows(b, a)
    }

    fn kind_allows(tile: TileKind, neighbor: TileKind) -> bool {
        tile.allowed_neighbors().contains(&neighbor)
    }

    fn choose_weighted_candidate<R: Rng>(
        candidates: &[usize],
        spawn_weights: &[u32],
        rng: &mut R,
    ) -> usize {
        if candidates.is_empty() {
            return 0;
        }

        let total_weight: u32 = candidates
            .iter()
            .map(|idx| spawn_weights.get(*idx).copied().unwrap_or(0))
            .sum();

        if total_weight == 0 {
            return *candidates.choose(rng).unwrap();
        }

        let mut roll = rng.gen_range(0..total_weight);
        
        for idx in candidates {

            let weight = spawn_weights.get(*idx).copied().unwrap_or(0);

            if roll < weight {
                return *idx;
            }
            roll -= weight;
        }

        *candidates.last().unwrap()
    }

    // Returns the valid cardinal neighbors of a cell along with their count (since the array is fixed-size)
    fn cardinal_neighbors(&self, x: usize, y: usize) -> ([(usize, usize); 4], usize) {
        let mut result = [(0, 0); 4];
        let mut len = 0;

        if y > 0 {
            result[len] = (x, y - 1);
            len += 1;
        }
        if y + 1 < self.height {
            result[len] = (x, y + 1);
            len += 1;
        }
        if x > 0 {
            result[len] = (x - 1, y);
            len += 1;
        }
        if x + 1 < self.width {
            result[len] = (x + 1, y);
            len += 1;
        }

        (result, len)
    }

    // Uses BFS to find a path from start to end that avoids tiles of blocked_kind
    fn find_path_avoiding_tile_kind<R: Rng>(
        &self,
        start: Coord,
        end: Coord,
        blocked_kind: TileKind,
        rng: &mut R,
    ) -> Option<Vec<Coord>> {
        let mut visited = vec![vec![false; self.width]; self.height];
        let mut prev = vec![vec![None; self.width]; self.height];
        let mut queue = VecDeque::new();

        visited[start.1][start.0] = true;
        queue.push_back(start);

        while let Some((x, y)) = queue.pop_front() {
            if (x, y) == end {
                break;
            }

            let (mut neighbors, count) = self.cardinal_neighbors(x, y);
            neighbors[..count].shuffle(rng);

            for &(nx, ny) in &neighbors[..count] {
                if visited[ny][nx] {
                    continue;
                }
                if (nx, ny) != end && self.tiles[self.idx(nx, ny)] == blocked_kind {
                    continue;
                }

                visited[ny][nx] = true;
                prev[ny][nx] = Some((x, y));
                queue.push_back((nx, ny));
            }
        }

        if !visited[end.1][end.0] {
            return None;
        }

        let mut path = Vec::new();
        let mut current = end;
        path.push(current);

        while current != start {
            let Some(parent) = prev[current.1][current.0] else {
                return None;
            };
            current = parent;
            path.push(current);
        }

        path.reverse();
        Some(path)
    }

    fn count_kind_in_8_neighbors(&self, x: usize, y: usize, target_kind: TileKind) -> usize {
        if self.width == 0 || self.height == 0 {
            return 0;
        }

        let mut count = 0;
        let x_start = x.saturating_sub(1);
        let y_start = y.saturating_sub(1);
        let x_end = usize::min(x + 1, self.width - 1);
        let y_end = usize::min(y + 1, self.height - 1);

        for ny in y_start..=y_end {
            for nx in x_start..=x_end {
                if nx == x && ny == y {
                    continue;
                }

                if self.tiles[self.idx(nx, ny)] == target_kind {
                    count += 1;
                }
            }
        }

        count
    }

    fn compute_8_neighbor_counts(&self, target_kind: TileKind) -> Vec<u8> {
        let mut counts = vec![0; self.tiles.len()];
        if self.width == 0 || self.height == 0 {
            return counts;
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.idx(x, y);
                counts[idx] = self.count_kind_in_8_neighbors(x, y, target_kind) as u8;
            }
        }

        counts
    }

    fn propagate_constraints<R: Rng>(
        &self,
        wave: &mut [Vec<Vec<usize>>],
        options: &[TileKind],
        queue: &mut VecDeque<Coord>,
        frontier: &mut BinaryHeap<EntropyEntry>,
        rng: &mut R,
    ) -> bool {
        while let Some((cx, cy)) = queue.pop_front() {
            let current_candidates = wave[cy][cx].clone();

            let (neighbors, count) = self.cardinal_neighbors(cx, cy);
            for &(nx, ny) in &neighbors[..count] {
                let previous_len = wave[ny][nx].len();

                // Get only candidates that are compatible with at least one of the current candidates
                wave[ny][nx].retain(|neighbor_idx| {
                    current_candidates.iter().any(|current_idx| {
                        Self::kinds_compatible(options[*current_idx], options[*neighbor_idx])
                    })
                });

                if wave[ny][nx].is_empty() {
                    return false;
                }

                // If the neighbors candidate list was reduced, add it to the frontier if it is not already there
                if wave[ny][nx].len() != previous_len {
                    let entropy = wave[ny][nx].len();
                    if entropy > 1 {
                        Self::push_entropy_candidate(frontier, nx, ny, entropy, rng);
                    }
                    queue.push_back((nx, ny));
                }
            }
        }

        true
    }

    fn push_entropy_candidate<R: Rng>(
        frontier: &mut BinaryHeap<EntropyEntry>,
        x: usize,
        y: usize,
        entropy: usize,
        rng: &mut R,
    ) {
        // The random tiebreaker keeps generation varied when entropies match.
        frontier.push(Reverse((entropy, rng.r#gen::<u64>(), x, y)));
    }

    fn pop_next_uncollapsed_cell(
        frontier: &mut BinaryHeap<EntropyEntry>,
        wave: &[Vec<Vec<usize>>],
    ) -> Option<Coord> {
        while let Some(Reverse((entropy, _, x, y))) = frontier.pop() {
            let current_entropy = wave[y][x].len();
            if current_entropy > 1 && current_entropy == entropy {
                return Some((x, y));
            }
        }

        None
    }

    fn finalize_wave<R: Rng>(
        &mut self,
        wave: Vec<Vec<Vec<usize>>>,
        options: &[TileKind],
        spawn_weights: &[u32],
        rng: &mut R,
    ) -> bool {
        for y in 0..self.height {
            for x in 0..self.width {
                if wave[y][x].is_empty() {
                    return false;
                }

                // If there is only one candidate, pick it, otherwise choose based on weights.
                let chosen = if wave[y][x].len() == 1 {
                    wave[y][x][0]
                } else {
                    Self::choose_weighted_candidate(&wave[y][x], spawn_weights, rng)
                };

                let idx = self.idx(x, y);
                self.tiles[idx] = options[chosen];
            }
        }

        true
    }
}
