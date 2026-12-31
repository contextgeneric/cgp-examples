use cgp::prelude::*;

use crate::components::{AreaCalculator, AreaCalculatorComponent};
use crate::traits::HasArea;
use crate::types::Circle;

/// Takes the area from the shape's own trait.
#[cgp_impl(new AreaFromTrait)]
impl<Shape: HasArea> AreaCalculator<Shape> {
    fn calculate_area(&self, shape: &Shape) -> f64 {
        shape.area()
    }
}

/// Calculates the area of the square sheet that a circle is cut from.
#[cgp_impl(new AreaOfSheet)]
impl AreaCalculator<Circle> {
    fn calculate_area(&self, shape: &Circle) -> f64 {
        let side = 2.0 * shape.radius;
        side * side
    }
}
