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
