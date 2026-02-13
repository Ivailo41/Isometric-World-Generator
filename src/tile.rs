#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum TileKind {
    Grass,
    ForestGround,
    Road,
    Water,
    Tree,
    Bush,
}

impl TileKind {
    pub fn allowed_neighbors(self) -> &'static [TileKind] {
        match self {
            TileKind::Grass => &[
                TileKind::Grass,
                TileKind::ForestGround,
                TileKind::Road,
                TileKind::Water,
                TileKind::Tree,
                TileKind::Bush,
            ],
            TileKind::ForestGround => &[TileKind::Grass, TileKind::ForestGround, TileKind::Road],
            TileKind::Road => &[
                TileKind::Road,
                TileKind::Grass,
                TileKind::Tree,
                TileKind::Bush,
            ],
            TileKind::Water => &[TileKind::Water, TileKind::Grass],
            TileKind::Tree => &[TileKind::Tree, TileKind::Grass, TileKind::Road],
            TileKind::Bush => &[TileKind::Bush, TileKind::Grass, TileKind::Road],
        }
    }
}
