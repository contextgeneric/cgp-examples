use cgp::prelude::*;

/// Calculates the area of a shape as the application chooses, which has an entry for each shape.
///
/// `#[derive_dispatch]` lets the entry of an enum be `UseDispatch`. The value marked with
/// `#[dispatch]` then goes to the entry of the shape that it holds.
#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait CanCalculateArea<Shape> {
    fn calculate_area(&self, #[dispatch] shape: &Shape) -> f64;
}
