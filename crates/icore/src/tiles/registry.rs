use std::collections::HashMap;

use crate::tiles::{TileDefinition, TileId, TileName, error::TileError};

#[derive(Default)]
pub struct TileRegistry {
    definitions: Vec<TileDefinition>,
    by_name: HashMap<TileName, TileId>,
}

impl TileRegistry {
    pub fn register(&mut self, definition: TileDefinition) -> Result<TileId, TileError> {
        if let Some(existing) = self.by_name.get(definition.name()) {
            tracing::warn!(
                name = %definition.name(),
                existing_id = existing.get(),
                "attempted to register duplicate tile"
            );
            return Err(TileError::Duplicate(definition.name().clone()));
        }

        let id = TileId::new(
            u16::try_from(self.definitions.len())
                .inspect_err(|_| {
                    tracing::error!(
                        attempted_name = %definition.name(),
                        "tile registry capacity exceeded"
                    )
                })
                .map_err(|_| TileError::Full)?,
        );

        let name = definition.name().clone();
        self.by_name.insert(name.clone(), id);
        self.definitions.push(definition);
        tracing::debug!(name = %name, tile_id = id.get(), "tile registered");
        Ok(id)
    }

    pub fn get(&self, id: TileId) -> Option<&TileDefinition> {
        self.definitions.get(id.get() as usize)
    }

    pub fn id(&self, name: &TileName) -> Option<TileId> {
        self.by_name.get(name).copied()
    }
}
