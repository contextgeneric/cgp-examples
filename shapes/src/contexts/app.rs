use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::components::AreaCalculatorComponent;
use crate::providers::AreaFromTrait;
use crate::types::{Circle, Rectangle, Shape, ShapePlus, Triangle};

pub struct App;

delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.[Circle, Rectangle, Triangle]: AreaFromTrait,
        @AreaCalculatorComponent.[Shape, ShapePlus]: UseDispatch,
    }
}

check_components! {
    App {
        AreaCalculatorComponent: [Shape, ShapePlus],
    }
}
