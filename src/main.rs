use eframe::{egui, App};
use rand::SeedableRng;
use project::{
    assets::Assets,
    renderer::{draw_world, RenderPalette},
    tile::TileKind,
    world::World,
};

struct MyApp {
    assets: Assets,
    world: Option<World>,
    map_width: usize,
    map_height: usize,
    tree_density: f32,
    bush_density: f32,
    offset_x: f32,
    offset_y: f32,
    last_drag_pos: Option<egui::Pos2>,
    tile_scale: f32,
    generation_seed: u64,
    grass_spawn_weight: u32,
    forest_spawn_weight: u32,
    water_spawn_weight: u32,
    init_error: Option<String>,
}

impl MyApp {
    fn init(&mut self, ctx: &egui::Context) {
        self.init_error = None;
        for warning in self.assets.load_from_assets_dir(ctx, "assets") {
            eprintln!("{warning}");
        }

        if self.assets.count_by_kind(TileKind::Road) == 0 {
            self.init_error = Some("No road texture found. Add assets/road.png.".to_string());
            return;
        }
        if self.assets.count_by_kind(TileKind::Water) == 0 {
            self.init_error = Some("No water texture found. Add assets/water.png.".to_string());
            return;
        }
        if self.assets.count_by_kind(TileKind::Grass) == 0 {
            self.init_error = Some(
                "No grass textures found. Add files like assets/grass.png or assets/grass1.png."
                    .to_string(),
            );
            return;
        }
        if self.assets.count_by_kind(TileKind::ForestGround) == 0 {
            eprintln!(
                "No forest texture found. Add assets/forest.png (or forest*.png) for dedicated forest ground."
            );
        }
        if self.assets.count_by_kind(TileKind::Tree) == 0 {
            eprintln!("No tree textures found. Add files like assets/tree.png or assets/tree1.png.");
        }
        if self.assets.count_by_kind(TileKind::Bush) == 0 {
            eprintln!("No bush textures found. Add files like assets/bush.png or assets/bush1.png.");
        }

        self.rebuild_world();
    }

    fn rebuild_world(&mut self) {
        let grass_count = self.assets.count_by_kind(TileKind::Grass);
        let tree_count = self.assets.count_by_kind(TileKind::Tree);
        let bush_count = self.assets.count_by_kind(TileKind::Bush);
        let has_road = self.assets.count_by_kind(TileKind::Road) > 0;
        let has_water = self.assets.count_by_kind(TileKind::Water) > 0;
        if grass_count > 0 && has_road && has_water {

            let mut rng = rand::rngs::StdRng::seed_from_u64(self.generation_seed);
            let mut world = World::new(self.map_width, self.map_height, TileKind::Grass);
            let options = [TileKind::Grass, TileKind::ForestGround, TileKind::Water];
            let spawn_weights = [
                self.grass_spawn_weight,
                self.forest_spawn_weight,
                self.water_spawn_weight,
            ];

            if !world.generate_wfc_map(&options, &spawn_weights, &mut rng) {
                let _ = world.generate_random_map(&options, &spawn_weights, &mut rng);
            }

            world.shape_water_lakes(TileKind::Water, TileKind::Grass, TileKind::ForestGround, 3);
            world.grow_forest_patches(
                TileKind::Grass,
                TileKind::ForestGround,
                TileKind::Water,
                0.015,
                0.85,
                0.18,
                6,
                &mut rng,
            );

            let road_count = usize::max(2, (self.map_width + self.map_height) / 30);

            world.carve_multiple_road_paths(
                TileKind::Road,
                TileKind::Grass,
                TileKind::Water,
                road_count,
                &mut rng,
            );

            world.plant_trees(
                tree_count,
                bush_count,
                TileKind::ForestGround,
                TileKind::Grass,
                TileKind::Water,
                TileKind::Road,
                self.tree_density,
                self.bush_density,
                &mut rng,
            );
            
            self.world = Some(world);
        }
    }
}

impl App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Optional UI panel for future controls
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.label("Isometric Tile Generator - Test Map");
            if let Some(error) = &self.init_error {
                ui.colored_label(egui::Color32::RED, error);
            }
            ui.separator();
            ui.horizontal(|ui| {
                let mut regenerate = false;

                ui.add(egui::Slider::new(&mut self.map_width, 2..=200).text("Tiles X"));
                ui.add(egui::Slider::new(&mut self.map_height, 2..=200).text("Tiles Y"));
                if ui.button("Regenerate").clicked() {
                    regenerate = true;
                }
                if ui.button("New Seed").clicked() {
                    self.generation_seed = rand::random::<u64>();
                    regenerate = true;
                }
                ui.label("Seed");
                if ui
                    .add(egui::DragValue::new(&mut self.generation_seed).speed(1.0))
                    .changed()
                {
                    regenerate = true;
                }

                if regenerate {
                    self.rebuild_world();
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut self.tile_scale, 0.25..=4.0).text("Tile Scale"));
                ui.add(egui::Slider::new(&mut self.tree_density, 0.0..=1.0).text("Tree Density"));
                ui.add(egui::Slider::new(&mut self.bush_density, 0.0..=1.0).text("Bush Density"));
            });
            ui.horizontal(|ui| {
                ui.label("Spawn Weights");
                ui.add(egui::Slider::new(&mut self.grass_spawn_weight, 0..=50).text("Grass"));
                ui.add(egui::Slider::new(&mut self.forest_spawn_weight, 0..=50).text("Forest"));
                ui.add(egui::Slider::new(&mut self.water_spawn_weight, 0..=50).text("Water"));
            });
        });

        // Main rendering panel
        egui::CentralPanel::default().show(ctx, |ui| {
            let panel_rect = ui.max_rect();

            let (is_pointer_down, pointer_pos) = ui.input(|i| (i.pointer.is_decidedly_dragging(), i.pointer.interact_pos()));
            if is_pointer_down {
                if let Some(pos) = pointer_pos {
                    if panel_rect.contains(pos) {
                        if let Some(last) = self.last_drag_pos {
                            let delta = pos - last;
                            self.offset_x += delta.x;
                            self.offset_y += delta.y;
                        }
                        self.last_drag_pos = Some(pos);
                    }
                }
            } else {
                self.last_drag_pos = None;
            }

            if is_pointer_down {
                ctx.request_repaint();
            }

            // Painter for custom drawing
            let painter = ui.painter_at(ui.max_rect());

            if let Some(world) = &self.world {
                let grasses = self.assets.textures_by_kind(TileKind::Grass);
                let mut forest_grounds = self.assets.textures_by_kind(TileKind::ForestGround);

                if forest_grounds.is_empty() {
                    forest_grounds = grasses.clone();
                }

                let roads = self.assets.textures_by_kind(TileKind::Road);
                let waters = self.assets.textures_by_kind(TileKind::Water);

                if roads.is_empty() || waters.is_empty() {
                    return;
                }

                let trees = self.assets.textures_by_kind(TileKind::Tree);
                let bushes = self.assets.textures_by_kind(TileKind::Bush);

                if grasses.is_empty() {
                    return;
                }

                if forest_grounds.is_empty() {
                    return;
                }

                let base_tile_width = 64.0;
                let base_tile_height = 64.0;
                let base_step_height = 35.0;

                let tile_width = base_tile_width * self.tile_scale;
                let tile_height = base_tile_height * self.tile_scale;
                let step_height = base_step_height * self.tile_scale;

                let palette = RenderPalette {
                    grasses,
                    forest_grounds,
                    roads,
                    waters,
                    trees,
                    bushes,
                };
                draw_world(
                    &painter,
                    world,
                    &palette,
                    tile_width,
                    step_height,  // grid step height in pixels
                    tile_height,  // sprite height in pixels
                    self.tile_scale,
                    self.generation_seed,
                    self.offset_x, // screen offset X
                    self.offset_y,  // screen offset Y
                );
            }
        });

    }
}

fn main() -> eframe::Result<()> {
    let app = MyApp {
        assets: Assets::new(),
        world: None,
        map_width: 30,
        map_height: 30,
        tree_density: 0.12,
        bush_density: 0.18,
        offset_x: 400.0,
        offset_y: 50.0,
        last_drag_pos: None,
        tile_scale: 1.0,
        generation_seed: 1,
        grass_spawn_weight: 10,
        forest_spawn_weight: 4,
        water_spawn_weight: 2,
        init_error: None,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1024.0, 768.0]),
        ..Default::default()
    };


    eframe::run_native(
        "Isometric Tile Generator",
        options,
        Box::new(|cc| {
            let mut app = app;
            app.init(&cc.egui_ctx);
            Box::new(app)
        }),
    )

}
