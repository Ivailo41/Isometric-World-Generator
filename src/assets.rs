use crate::tile::TileKind;
use egui::{ColorImage, Context, TextureHandle};
use image::GenericImageView;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Assets {
    textures: HashMap<TileKind, Vec<TextureHandle>>,
}

impl Assets {
    pub fn new() -> Self {
        Assets {
            textures: HashMap::new(),
        }
    }

    fn clear(&mut self) {
        self.textures.clear();
    }

    fn load(
        ctx: &Context,
        name: &str,
        path: impl AsRef<Path>,
    ) -> Result<TextureHandle, String> {
        let image = image::open(&path).map_err(|e| e.to_string())?;
        let rgba = image.to_rgba8();
        let (width, height) = image.dimensions();
        let color_image = ColorImage::from_rgba_unmultiplied(
            [width as usize, height as usize],
            &rgba,
        );

        Ok(ctx.load_texture(name, color_image, egui::TextureOptions::NEAREST))
    }

    fn kind_from_stem(stem: &str) -> Option<TileKind> {
        let stem = stem.to_ascii_lowercase();
        if stem.starts_with("grass") {
            Some(TileKind::Grass)
        } else if stem.starts_with("forest") {
            Some(TileKind::ForestGround)
        } else if stem.starts_with("road") {
            Some(TileKind::Road)
        } else if stem.starts_with("water") {
            Some(TileKind::Water)
        } else if stem.starts_with("tree") {
            Some(TileKind::Tree)
        } else if stem.starts_with("bush") {
            Some(TileKind::Bush)
        } else {
            None
        }
    }

    fn key_prefix(kind: TileKind) -> &'static str {
        match kind {
            TileKind::Grass => "grass",
            TileKind::ForestGround => "forest",
            TileKind::Road => "road",
            TileKind::Water => "water",
            TileKind::Tree => "tree",
            TileKind::Bush => "bush",
        }
    }

    pub fn load_from_assets_dir(&mut self, ctx: &Context, dir: impl AsRef<Path>) -> Vec<String> {
        self.clear();
        let mut warnings = Vec::new();
        let mut files: HashMap<TileKind, Vec<PathBuf>> = HashMap::new();

        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(err) => {
                warnings.push(format!("Failed to read assets directory: {err}"));
                return warnings;
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
                continue;
            };
            if !ext.eq_ignore_ascii_case("png") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let Some(kind) = Self::kind_from_stem(stem) else {
                continue;
            };
            files.entry(kind).or_default().push(path);
        }

        for paths in files.values_mut() {
            paths.sort();
        }

        let order = [
            TileKind::Road,
            TileKind::Water,
            TileKind::Grass,
            TileKind::ForestGround,
            TileKind::Tree,
            TileKind::Bush,
        ];

        for kind in order {
            if let Some(paths) = files.get(&kind) {
                for (i, path) in paths.iter().enumerate() {
                    let key = format!("{}_{}", Self::key_prefix(kind), i);
                    match Self::load(ctx, &key, path) {
                        Ok(texture) => self.textures.entry(kind).or_default().push(texture),
                        Err(err) => warnings.push(format!("Failed to load {} ({err})", path.display())),
                    }
                }
            }
        }

        warnings
    }

    pub fn textures_by_kind(&self, kind: TileKind) -> Vec<&TextureHandle> {
        let Some(textures) = self.textures.get(&kind) else {
            return Vec::new();
        };
        textures.iter().collect()
    }

    pub fn first_by_kind(&self, kind: TileKind) -> Option<&TextureHandle> {
        self.textures.get(&kind)?.first()
    }

    pub fn count_by_kind(&self, kind: TileKind) -> usize {
        self.textures.get(&kind).map_or(0, Vec::len)
    }

}
