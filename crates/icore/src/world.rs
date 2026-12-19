use std::collections::{BTreeMap};

use glam::Vec2;

use crate::{Entity, EntityId, Map, TileRegistry};

pub struct World {
    map: Map,
    tiles: TileRegistry,
    entities: BTreeMap<EntityId, Entity>,
    next_id: u32,
}

impl World {
    pub fn new(map: Map, tiles: TileRegistry) -> Self {
        Self { map, tiles, entities: BTreeMap::new(), next_id: 0 }
    }

    pub fn spawn(&mut self, position: Vec2, size: Vec2) -> EntityId {
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        let entity = Entity { id, position, velocity: Vec2::ZERO, size };
        self.entities.insert(id, entity);
        id
    }

    pub fn despawn(&mut self, id: EntityId) -> Option<Entity> {
        self.entities.remove(&id)
    }

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    pub fn step() {}
}