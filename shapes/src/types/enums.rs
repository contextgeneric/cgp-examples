use cgp::prelude::*;

use crate::types::{Circle, Rectangle, Triangle};

#[derive(Debug, PartialEq, CgpData)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

/// Has every variant of [`Shape`] and one more. The order of the variants does not matter for a
/// conversion.
#[derive(Debug, PartialEq, CgpData)]
pub enum ShapePlus {
    Triangle(Triangle),
    Rectangle(Rectangle),
    Circle(Circle),
}

/// Has the one variant of [`ShapePlus`] that [`Shape`] lacks.
#[derive(Debug, PartialEq, CgpData)]
pub enum TriangleOnly {
    Triangle(Triangle),
}
