use cgp::prelude::*;

use crate::components::{AreaCalculator, AreaCalculatorComponent};

/// Scales the area that another provider calculates, so that scaling is written once for every
/// shape.
#[cgp_impl(new ScaledAreaCalculator<InnerCalculator>)]
#[use_provider(InnerCalculator: AreaCalculator)]
impl<InnerCalculator> AreaCalculator {
    fn area(&self, #[implicit] scale_factor: f64) -> f64 {
        InnerCalculator::area(self) * scale_factor * scale_factor
    }
}
