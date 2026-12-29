use cgp::prelude::*;

use crate::components::AreaCalculatorComponent;
use crate::providers::{RectangleAreaCalculator, ScaledAreaCalculator};

#[derive(HasField)]
pub struct ScaledRectangle {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
}

delegate_and_check_components! {
    ScaledRectangle {
        AreaCalculatorComponent: ScaledAreaCalculator<RectangleAreaCalculator>,
    }
}
