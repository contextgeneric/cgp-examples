use cgp::prelude::*;

use crate::components::{AreaCalculator, AreaCalculatorComponent};

#[cgp_impl(new RectangleAreaCalculator)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}
