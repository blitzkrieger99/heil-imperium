use std::collections::HashMap;

use crate::tiles::{TileDefinition, TileId, TileName, error::TileError};

#[derive(Default)]
pub struct TileRegistry {
    definitions: Vec<TileDefinition>,
    by_name: HashMap<TileName, TileId>,
}

impl TileRegistry {
    pub fn register(&mut self, definition: TileDefinition) -> Result<TileId, TileError> {
        if self.by_name.contains_key(definition.name()) {
            return Err(TileError::Duplicate(definition.name().clone()));
        }
        let id = TileId::new(u16::try_from(self.definitions.len()).map_err(|_| TileError::Full)?);
        self.by_name.insert(definition.name().clone(), id);
        self.definitions.push(definition);
        Ok(id)
    }

    pub fn get(&self, id: TileId) -> Option<&TileDefinition> {
        self.definitions.get(id.get() as usize)
    }

    pub fn id(&self, name: &TileName) -> Option<TileId> {
        self.by_name.get(name).copied()
    }
}
