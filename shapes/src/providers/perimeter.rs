use core::f64::consts::PI;

use cgp::prelude::*;

use crate::components::{PerimeterCalculator, PerimeterCalculatorComponent};

#[cgp_impl(new CirclePerimeter)]
impl PerimeterCalculator {
    fn perimeter(&self, #[implicit] radius: f64) -> f64 {
        2.0 * PI * radius
    }
}

#[cgp_impl(new RectanglePerimeter)]
impl PerimeterCalculator {
    fn perimeter(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        2.0 * (width + height)
    }
}
