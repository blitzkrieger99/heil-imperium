#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub struct TileId(u16);

impl TileId {
    pub(crate) const fn new(id: u16) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileName(String);

impl TileName {
    /// Creates a new `TileName` from a string.
    ///
    /// # Panics
    ///
    /// This function will panic if the provided string is empty.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        assert!(!name.is_empty(), "TileName cannot be empty");
        Self(name)
    }

    /// Creates a new `TileName` from a string.
    ///
    /// # Returns
    ///
    /// `None` if it is empty.
    pub fn try_new(name: impl Into<String>) -> Option<Self> {
        let name = name.into();
        (!name.is_empty()).then_some(Self(name))
    }

    /// Returns the string slice of the `TileName`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for TileName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for TileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
