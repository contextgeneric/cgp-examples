use core::f64::consts::PI;

use cgp_example_area::components::CanCalculateArea;
use cgp_example_area::contexts::{PlainCircle, PlainRectangle, ScaledCircle, ScaledRectangle};
use cgp_example_area::functions::{RectangleArea, ScaledRectangleArea};

const PLAIN_RECTANGLE: PlainRectangle = PlainRectangle {
    width: 2.0,
    height: 3.0,
};

const SCALED_RECTANGLE: ScaledRectangle = ScaledRectangle {
    width: 3.0,
    height: 4.0,
    scale_factor: 2.0,
};

#[test]
fn functions_serve_every_shape_with_their_fields() {
    assert_eq!(PLAIN_RECTANGLE.rectangle_area(), 6.0);
    assert_eq!(SCALED_RECTANGLE.rectangle_area(), 12.0);
    assert_eq!(SCALED_RECTANGLE.scaled_rectangle_area(), 48.0);
}

#[test]
fn each_shape_uses_the_provider_of_its_wiring() {
    assert_eq!(PLAIN_RECTANGLE.area(), 6.0);
    assert_eq!(PlainCircle { radius: 4.0 }.area(), 16.0 * PI);
}

#[test]
fn one_provider_scales_the_area_of_any_shape() {
    let circle = ScaledCircle {
        radius: 3.0,
        scale_factor: 2.0,
    };

    assert_eq!(SCALED_RECTANGLE.area(), 48.0);
    assert_eq!(circle.area(), 36.0 * PI);
}
