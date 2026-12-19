use std::{collections::BTreeMap, time::Duration};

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
        Self {
            map,
            tiles,
            entities: BTreeMap::new(),
            next_id: 0,
        }
    }

    pub fn spawn(&mut self, position: Vec2, size: Vec2) -> EntityId {
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        let entity = Entity {
            id,
            position,
            velocity: Vec2::ZERO,
            size,
        };
        self.entities.insert(id, entity);
        id
    }

    pub fn despawn(&mut self, id: EntityId) -> Option<Entity> {
        self.entities.remove(&id)
    }

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    pub fn step(&mut self, dt: Duration) {
        let dt = dt.as_secs_f32();
        for entity in self.entities.values_mut() {
            entity.position += entity.velocity * dt;
        }
    }

    pub fn map(self) -> Map {
        self.map
    }

    pub fn tiles(self) -> TileRegistry {
        self.tiles
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use glam::{IVec2, Vec2};

    use crate::tiles::{TileDefinition, TileId, TileName};

    use super::*;

    fn fixture() -> (World, TileId) {
        let mut tiles = TileRegistry::default();
        let tile_id = tiles
            .register(TileDefinition::new(TileName::new("floor"), false))
            .unwrap();
        let map = Map::new(2, 2, tile_id);
        (World::new(map, tiles), tile_id)
    }

    #[test]
    fn new_world_has_no_entities() {
        let (world, _) = fixture();

        assert_eq!(world.entities().count(), 0);
    }

    #[test]
    fn spawn_assigns_unique_ids_and_entity_data() {
        let (mut world, _) = fixture();

        let first = world.spawn(Vec2::new(1.0, 2.0), Vec2::new(0.5, 1.0));
        let second = world.spawn(Vec2::new(-3.0, 4.0), Vec2::splat(2.0));

        assert_ne!(first, second);
        let first_entity = world.entity(first).unwrap();
        assert_eq!(first_entity.id, first);
        assert_eq!(first_entity.position, Vec2::new(1.0, 2.0));
        assert_eq!(first_entity.velocity, Vec2::ZERO);
        assert_eq!(first_entity.size, Vec2::new(0.5, 1.0));
    }

    #[test]
    fn despawn_returns_entity_and_removes_it() {
        let (mut world, _) = fixture();
        let id = world.spawn(Vec2::new(3.0, 5.0), Vec2::ONE);

        let removed = world.despawn(id).unwrap();

        assert_eq!(removed.id, id);
        assert_eq!(removed.position, Vec2::new(3.0, 5.0));
        assert!(world.entity(id).is_none());
    }

    #[test]
    fn despawning_unknown_id_returns_none() {
        let (mut world, _) = fixture();

        assert!(world.despawn(EntityId::new(999)).is_none());
    }

    #[test]
    fn step_moves_entities_by_velocity_and_delta_time() {
        let (mut world, _) = fixture();
        let id = world.spawn(Vec2::new(1.0, 2.0), Vec2::ONE);
        let entity_mut = world.entities.get_mut(&id).unwrap();
        entity_mut.velocity = Vec2::new(4.0, -2.0);

        world.step(Duration::from_millis(500));

        let moved = world.entity(id).unwrap();
        assert_eq!(moved.position, Vec2::new(3.0, 1.0));
        assert_eq!(moved.velocity, Vec2::new(4.0, -2.0));
    }

    #[test]
    fn entities_iterator_returns_spawned_entities_in_id_order() {
        let (mut world, _) = fixture();
        let first = world.spawn(Vec2::new(1.0, 0.0), Vec2::ONE);
        let second = world.spawn(Vec2::new(2.0, 0.0), Vec2::ONE);

        let entities: Vec<_> = world.entities().collect();

        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].id, first);
        assert_eq!(entities[1].id, second);
    }

    #[test]
    fn map_and_tiles_are_available_after_world_creation() {
        let (world, tile_id) = fixture();

        let map = world.map();
        assert_eq!(map.get(IVec2::new(1, 1)), Some(tile_id));

        let (world, tile_id) = fixture();
        let tiles = world.tiles();
        assert_eq!(tiles.get(tile_id).unwrap().name().as_str(), "floor");
    }
}
