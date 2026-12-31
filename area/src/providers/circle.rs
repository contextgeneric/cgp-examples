use core::f64::consts::PI;

use cgp::prelude::*;

use crate::components::{AreaCalculator, AreaCalculatorComponent};

#[cgp_impl(new CircleAreaCalculator)]
impl AreaCalculator {
    fn area(&self, #[implicit] radius: f64) -> f64 {
        PI * radius * radius
    }
}
