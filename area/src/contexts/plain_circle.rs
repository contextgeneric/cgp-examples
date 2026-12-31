use cgp::prelude::*;

use crate::components::AreaCalculatorComponent;
use crate::providers::CircleAreaCalculator;

#[derive(HasField)]
pub struct PlainCircle {
    pub radius: f64,
}

delegate_and_check_components! {
    PlainCircle {
        AreaCalculatorComponent: CircleAreaCalculator,
    }
}
