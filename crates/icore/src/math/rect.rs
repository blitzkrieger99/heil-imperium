use glam::Vec2;

/// A two-dimensional axis-aligned rectangle.
///
/// `position` is the rectangle center and `size` contains its width and height.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub position: Vec2,
    pub size: Vec2,
}

impl Rect {
    pub fn new(position: Vec2, size: Vec2) -> Self {
        Self { position, size }
    }

    pub fn from_xywh(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self::from_center_size(
            Vec2::new(x + width * 0.5, y + height * 0.5),
            Vec2::new(width, height),
        )
    }

    pub fn from_min_max(min: Vec2, max: Vec2) -> Self {
        Self {
            position: (min + max) * 0.5,
            size: max - min,
        }
    }

    pub fn from_center_size(center: Vec2, size: Vec2) -> Self {
        Self::new(center, size)
    }

    pub fn min(self) -> Vec2 {
        self.position - self.size * 0.5
    }

    pub fn max(self) -> Vec2 {
        self.position + self.size * 0.5
    }

    pub fn center(self) -> Vec2 {
        self.position
    }

    pub fn size(self) -> Vec2 {
        self.size
    }

    pub fn half_size(self) -> Vec2 {
        self.size * 0.5
    }

    pub fn left(self) -> f32 {
        self.min().x
    }

    pub fn right(self) -> f32 {
        self.max().x
    }

    pub fn bottom(self) -> f32 {
        self.min().y
    }

    pub fn top(self) -> f32 {
        self.max().y
    }

    pub fn contains(self, point: Vec2) -> bool {
        let min = self.min();
        let max = self.max();
        point.x >= min.x && point.x <= max.x && point.y >= min.y && point.y <= max.y
    }

    pub fn contains_point(self, point: Vec2) -> bool {
        self.contains(point)
    }

    pub fn intersects(self, other: Self) -> bool {
        self.left() < other.right()
            && self.right() > other.left()
            && self.bottom() < other.top()
            && self.top() > other.bottom()
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.intersects(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_xywh_uses_x_y_width_and_height() {
        let rect = Rect::from_xywh(2.0, 3.0, 4.0, 5.0);

        assert_eq!(rect.min(), Vec2::new(2.0, 3.0));
        assert_eq!(rect.max(), Vec2::new(6.0, 8.0));
    }

    #[test]
    fn contains_point_with_two_axes() {
        let rect = Rect::new(Vec2::new(3.0, 4.0), Vec2::new(2.0, 2.0));

        assert!(rect.contains(Vec2::new(3.0, 4.0)));
        assert!(rect.contains(Vec2::new(4.0, 5.0)));
        assert!(!rect.contains(Vec2::new(4.1, 4.0)));
        assert!(!rect.contains(Vec2::new(3.0, 5.1)));
    }

    #[test]
    fn intersections_require_overlap_on_both_axes() {
        let first = Rect::new(Vec2::new(2.0, 2.0), Vec2::new(4.0, 4.0));

        assert!(first.intersects(Rect::new(Vec2::new(4.0, 2.0), Vec2::new(1.0, 4.0))));
        assert!(!first.intersects(Rect::new(Vec2::new(7.0, 2.0), Vec2::new(2.0, 4.0))));
        assert!(!first.intersects(Rect::new(Vec2::new(2.0, 7.0), Vec2::new(4.0, 2.0))));
    }
}
