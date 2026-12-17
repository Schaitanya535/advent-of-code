//! A 2D point / vector for grid puzzles.
//!
//! Convention: `x` is the row (grows downward), `y` is the column (grows right),
//! so a point indexes a grid as `grid[x][y]`. Rotations are named by how they look
//! on screen with that convention.

use std::{
    fmt::Display,
    ops::{Add, Mul, Neg, Sub},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point<T> {
    pub fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}

impl<T: Copy + Neg<Output = T>> Point<T> {
    /// Quarter turn clockwise on screen: right (0,1) -> down (1,0) -> left (0,-1) -> up (-1,0).
    pub fn rot_cw(self) -> Self {
        Point::new(self.y, -self.x)
    }

    /// Quarter turn counter-clockwise on screen: right (0,1) -> up (-1,0).
    pub fn rot_ccw(self) -> Self {
        Point::new(-self.y, self.x)
    }
}

impl<T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T>> Point<T> {
    /// 0 when the two vectors are perpendicular.
    pub fn dot(self, o: Self) -> T {
        self.x * o.x + self.y * o.y
    }

    /// Sign says which way `o` turns from `self`; 0 when they are parallel.
    pub fn cross(self, o: Self) -> T {
        self.x * o.y - self.y * o.x
    }
}

impl<T: Display> Display for Point<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// Distances need `abs`, which has no std trait, so they are written once per integer type.
macro_rules! distances {
    ($($t:ty),*) => {$(
        impl Point<$t> {
            /// Grid steps between two points moving only up/down/left/right: |dx| + |dy|.
            pub fn manhattan(self, o: Self) -> $t {
                (self.x - o.x).abs() + (self.y - o.y).abs()
            }

            /// Squared straight-line distance. Exact, so prefer it for comparing distances.
            pub fn dist_sq(self, o: Self) -> $t {
                let d = self - o;
                d.dot(d)
            }

            /// Straight-line (Euclidean) distance: sqrt(dx² + dy²).
            pub fn dist(self, o: Self) -> f64 {
                (self.dist_sq(o) as f64).sqrt()
            }
        }
    )*};
}
distances!(i32, i64, isize);

/// point + vector = point moved; vector + vector = combined move.
impl<T: Add<Output = T>> Add for Point<T> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

/// point - point = the vector from `o` to `self`.
impl<T: Sub<Output = T>> Sub for Point<T> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

/// Scale a vector: `d * 2`.
impl<T: Copy + Mul<Output = T>> Mul<T> for Point<T> {
    type Output = Self;
    fn mul(self, k: T) -> Self {
        Point::new(self.x * k, self.y * k)
    }
}

impl<T: Neg<Output = T>> Neg for Point<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Point::new(-self.x, -self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_cycles_on_screen() {
        let right = Point::new(0, 1);
        let down = Point::new(1, 0);
        assert_eq!(right.rot_cw(), down);
        assert_eq!(down.rot_ccw(), right);
        assert_eq!(right.rot_cw().rot_cw().rot_cw().rot_cw(), right);
    }

    #[test]
    fn square_from_one_side() {
        // the day 3 part 2 example
        let (p, q) = (Point::new(0, 4), Point::new(4, 6));
        let t = (q - p).rot_cw();
        assert_eq!(p + t, Point::new(2, 0));
        assert_eq!(q + t, Point::new(6, 2));
        assert_eq!((q - p).dot(t), 0);
    }

    #[test]
    fn ops() {
        let d = Point::new(2, -3);
        assert_eq!(d * 2, Point::new(4, -6));
        assert_eq!(-d, Point::new(-2, 3));
        assert_eq!(Point::new(1, 0).cross(Point::new(0, 1)), 1);
    }

    #[test]
    fn distances() {
        let (p, q): (Point<i32>, _) = (Point::new(1, 1), Point::new(4, 5));
        assert_eq!(p.manhattan(q), 7);
        assert_eq!(p.dist_sq(q), 25);
        assert_eq!(p.dist(q), 5.0);
    }
}
