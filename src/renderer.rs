use crate::{
    tile::TileKind,
    world::{World, WorldObject},
};
use egui::{Painter, Pos2, Rect, TextureHandle};

pub struct RenderPalette<'a> {
    pub grasses: Vec<&'a TextureHandle>,
    pub forest_grounds: Vec<&'a TextureHandle>,
    pub roads: Vec<&'a TextureHandle>,
    pub waters: Vec<&'a TextureHandle>,
    pub trees: Vec<&'a TextureHandle>,
    pub bushes: Vec<&'a TextureHandle>,
}

impl<'a> RenderPalette<'a> {
    fn ground_texture(&self, kind: TileKind, x: usize, y: usize, seed: u64) -> Option<&TextureHandle> {
        let textures = match kind {
            TileKind::Grass => &self.grasses,
            TileKind::ForestGround => &self.forest_grounds,
            TileKind::Road => &self.roads,
            TileKind::Water => &self.waters,
            TileKind::Tree => return None,
            TileKind::Bush => return None,
        };
        // Pick a texture variant based on tile position and world seed for visual variety
        Self::pick_variant(textures, kind, x, y, seed)
    }

    fn pick_variant(
        textures: &[&'a TextureHandle],
        kind: TileKind,
        x: usize,
        y: usize,
        seed: u64,
    ) -> Option<&'a TextureHandle> {
        if textures.is_empty() {
            return None;
        }
        let idx = Self::variant_index(kind, x, y, seed, textures.len());
        textures.get(idx).copied().or_else(|| textures.first().copied())
    }

    // Simple hash function to pick a variant based on tile position and world seed
    fn variant_index(kind: TileKind, x: usize, y: usize, seed: u64, variant_count: usize) -> usize {
        if variant_count <= 1 {
            return 0;
        }
        let mut h = seed ^ ((x as u64) << 32) ^ (y as u64);
        h ^= (kind as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^= h >> 33;
        (h as usize) % variant_count
    }

    fn object_texture(&self, object: WorldObject) -> Option<&TextureHandle> {
        match object {
            WorldObject::Tree(variant) => self.trees.get(variant).copied(),
            WorldObject::Bush(variant) => self.bushes.get(variant).copied(),
        }
    }
}

pub fn draw_world(
    painter: &Painter,
    world: &World,
    palette: &RenderPalette<'_>,
    tile_width: f32,
    step_height: f32,
    sprite_height: f32,
    tile_scale: f32,
    world_seed: u64,
    offset_x: f32,
    offset_y: f32,
) {
    for y in 0..world.height {
        for x in 0..world.width {
            let Some(ground) = palette.ground_texture(world.tile_at(x, y), x, y, world_seed) else {
                continue;
            };

            //grid coords to isometric screen coords
            let iso_x = (x as f32 - y as f32) * tile_width / 2.0 + offset_x;
            let iso_y = (x as f32 + y as f32) * step_height / 2.0 + offset_y;

            let anchor_x = 0.5;
            let anchor_y = 1.0;
            let ground_dx = 0.0 * tile_scale;
            let ground_dy = 0.0 * tile_scale;

            // Position the tile rect according to anchor
            let rect = Rect::from_min_size(
                Pos2::new(
                    iso_x - tile_width * anchor_x + ground_dx,
                    iso_y - sprite_height * anchor_y + ground_dy,
                ),
                egui::vec2(tile_width, sprite_height),
            );

            // Draw the tile's texture
            painter.add(egui::Shape::image(
                ground.id(),
                rect,
                egui::Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                egui::Color32::WHITE,
            ));

            // Draw the object on top of the tile, if any
            if let Some(world_object) = world.object_at(x, y) {
                let Some(object) = palette.object_texture(world_object) else {
                    continue;
                };
                let obj_anchor_x = 0.5;
                let obj_anchor_y = 1.0;
                let (obj_dx, obj_dy) = match world_object {
                    WorldObject::Tree(_) => (0.0, -30.0),
                    WorldObject::Bush(_) => (0.0, -25.0),
                };
                let obj_dx = obj_dx * tile_scale;
                let obj_dy = obj_dy * tile_scale;
                let [tex_w, tex_h] = object.size();
                let object_height = if tex_w > 0 {
                    tile_width * (tex_h as f32 / tex_w as f32)
                } else {
                    sprite_height
                };
                let object_rect = Rect::from_min_size(
                    Pos2::new(
                        iso_x - tile_width * obj_anchor_x + obj_dx,
                        iso_y - object_height * obj_anchor_y + obj_dy,
                    ),
                    egui::vec2(tile_width, object_height),
                );

                painter.add(egui::Shape::image(
                    object.id(),
                    object_rect,
                    egui::Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                    egui::Color32::WHITE,
                ));
            }
        }
    }
}
