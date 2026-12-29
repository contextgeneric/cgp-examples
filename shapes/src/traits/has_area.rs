use core::f64::consts::PI;

use cgp::prelude::*;

use crate::types::{Circle, Rectangle, Triangle};

/// The macro implements the trait for every enum that derives `CgpData` and whose shapes all
/// implement it.
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl HasArea for Triangle {
    fn area(&self) -> f64 {
        self.base * self.height / 2.0
    }
}
