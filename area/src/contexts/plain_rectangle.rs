use cgp::prelude::*;

use crate::components::AreaCalculatorComponent;
use crate::providers::RectangleAreaCalculator;

#[derive(HasField)]
pub struct PlainRectangle {
    pub width: f64,
    pub height: f64,
}

delegate_and_check_components! {
    PlainRectangle {
        AreaCalculatorComponent: RectangleAreaCalculator,
    }
}
