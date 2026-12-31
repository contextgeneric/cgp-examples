use cgp::prelude::*;

use crate::components::AreaCalculatorComponent;
use crate::providers::{CircleAreaCalculator, ScaledAreaCalculator};

#[derive(HasField)]
pub struct ScaledCircle {
    pub radius: f64,
    pub scale_factor: f64,
}

delegate_and_check_components! {
    ScaledCircle {
        AreaCalculatorComponent: ScaledAreaCalculator<CircleAreaCalculator>,
    }
}
