//! The tables of the shapes themselves, for the one component that dispatches on its receiver.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::components::PerimeterCalculatorComponent;
use crate::providers::{CirclePerimeter, RectanglePerimeter};
use crate::types::{Circle, Rectangle, Shape};

delegate_and_check_components! {
    Circle {
        PerimeterCalculatorComponent: CirclePerimeter,
    }
}

delegate_and_check_components! {
    Rectangle {
        PerimeterCalculatorComponent: RectanglePerimeter,
    }
}

delegate_and_check_components! {
    Shape {
        PerimeterCalculatorComponent: UseDispatch,
    }
}
