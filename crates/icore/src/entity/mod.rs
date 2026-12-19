use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct EntityId(u32);

impl EntityId {
    pub(crate) const fn new(id: u32) -> Self {
        Self(id)
    }
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub id: EntityId,
    pub position: Vec2, // center, in tiles
    pub velocity: Vec2, // tiles per second
    pub size: Vec2,     // in tiles
}
