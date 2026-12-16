use crate::tiles::TileName;

#[derive(Clone, Debug)]
pub struct TileDefinition {
    name: TileName,
    solid: bool,
}

impl TileDefinition {
    pub fn new(name: TileName, solid: bool) -> Self {
        Self { name, solid }
    }
    pub fn name(&self) -> &TileName {
        &self.name
    }
    pub fn solid(&self) -> bool {
        self.solid
    }
}
