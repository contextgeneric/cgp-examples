use cgp::prelude::*;

/// Reads both sides from the shape's own fields, so it serves every shape that has them.
#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

/// Calls the function above through the trait that `#[cgp_fn]` names after it, and needs one field
/// more.
#[cgp_fn]
#[uses(RectangleArea)]
pub fn scaled_rectangle_area(&self, #[implicit] scale_factor: f64) -> f64 {
    self.rectangle_area() * scale_factor * scale_factor
}
