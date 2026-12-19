use glam::IVec2;

use crate::tiles::{TileId, TileRegistry};

pub struct Map {
    width: u32,
    height: u32,
    tiles: Vec<TileId>,
}

impl Map {
    pub fn new(width: u32, height: u32, fill: TileId) -> Self {
        let tiles = vec![fill; width as usize * height as usize];
        Self {
            width,
            height,
            tiles,
        }
    }

    fn index(&self, p: IVec2) -> Option<usize> {
        let x = u32::try_from(p.x).ok().filter(|&x| x < self.width)?;
        let y = u32::try_from(p.y).ok().filter(|&y| y < self.height)?;
        Some(y as usize * self.width as usize + x as usize)
    }

    pub fn get(&self, p: IVec2) -> Option<TileId> {
        self.index(p).map(|i| self.tiles[i])
    }

    pub fn set(&mut self, p: IVec2, id: TileId) -> bool {
        let Some(i) = self.index(p) else { return false };
        self.tiles[i] = id;
        true
    }

    pub fn is_solid(&self, p: IVec2, registry: &TileRegistry) -> bool {
        self.get(p)
            .and_then(|id| registry.get(id))
            .is_none_or(|d| d.solid())
    }
}

#[cfg(test)]
mod tests {
    use crate::tiles::{TileDefinition, TileError, TileName};

    use super::*;

    fn floor() -> TileDefinition {
        TileDefinition::new(TileName::new("floor"), false)
    }

    #[test]
    fn outside_is_solid() {
        let mut registry = TileRegistry::default();
        let id = registry.register(floor()).unwrap();
        let map = Map::new(2, 2, id);

        assert!(!map.is_solid(IVec2::new(1, 1), &registry));
        assert!(map.is_solid(IVec2::new(-1, 0), &registry));
        assert!(map.is_solid(IVec2::new(2, 0), &registry));
    }

    #[test]
    fn duplicate_is_rejected() {
        let mut registry = TileRegistry::default();
        registry.register(floor()).unwrap();

        assert!(matches!(
            registry.register(floor()),
            Err(TileError::Duplicate(_))
        ));
    }
}
