use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::components::AreaCalculatorComponent;
use crate::providers::{AreaFromTrait, AreaOfSheet};
use crate::types::{Circle, Rectangle, Shape, ShapePlus, Triangle};

/// Counts the material that each shape needs, so a circle takes the whole sheet that it is cut
/// from. Only the entry of the circle differs from [`App`](super::App).
pub struct CuttingApp;

delegate_components! {
    CuttingApp {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: AreaOfSheet,
        @AreaCalculatorComponent.[Rectangle, Triangle]: AreaFromTrait,
        @AreaCalculatorComponent.[Shape, ShapePlus]: UseDispatch,
    }
}

check_components! {
    CuttingApp {
        AreaCalculatorComponent: [Shape, ShapePlus],
    }
}
