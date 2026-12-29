use cgp::prelude::*;

/// Calculates the perimeter of the shape itself. The receiver is what the enum dispatches on, so
/// each shape and each enum has a table of its own.
#[cgp_component(PerimeterCalculator)]
#[derive_dispatch]
pub trait CanCalculatePerimeter {
    fn perimeter(#[dispatch] &self) -> f64;
}
