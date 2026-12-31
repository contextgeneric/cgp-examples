use cgp::prelude::*;

/// One interface for every shape. A function has a single implementation, and here each shape
/// chooses its own.
#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
