use core::f64::consts::PI;

use cgp_example_shapes::components::{CanCalculateArea, CanCalculatePerimeter};
use cgp_example_shapes::contexts::{App, CuttingApp};
use cgp_example_shapes::traits::{CanScale, HasArea};
use cgp_example_shapes::types::{Circle, Rectangle, Shape, ShapePlus, Triangle};

const CIRCLE: Circle = Circle { radius: 5.0 };

const RECTANGLE: Rectangle = Rectangle {
    width: 2.0,
    height: 3.0,
};

const TRIANGLE: Triangle = Triangle {
    base: 4.0,
    height: 3.0,
};

#[test]
fn an_enum_has_the_area_of_the_shape_that_it_holds() {
    assert_eq!(Shape::Circle(CIRCLE).area(), 25.0 * PI);
    assert_eq!(Shape::Rectangle(RECTANGLE).area(), 6.0);
    assert_eq!(ShapePlus::Triangle(TRIANGLE).area(), 6.0);
}

#[test]
fn scaling_an_enum_changes_the_shape_that_it_holds() {
    let mut shape = Shape::Rectangle(RECTANGLE);
    shape.scale(2.0);

    assert_eq!(
        shape,
        Shape::Rectangle(Rectangle {
            width: 4.0,
            height: 6.0,
        }),
    );
}

#[test]
fn an_application_sends_an_enum_to_the_entry_of_its_shape() {
    assert_eq!(App.calculate_area(&Shape::Circle(CIRCLE)), 25.0 * PI);
    assert_eq!(App.calculate_area(&ShapePlus::Triangle(TRIANGLE)), 6.0);
}

#[test]
fn one_entry_changes_one_shape() {
    assert_eq!(CuttingApp.calculate_area(&Shape::Circle(CIRCLE)), 100.0);
    assert_eq!(CuttingApp.calculate_area(&Shape::Rectangle(RECTANGLE)), 6.0);
}

#[test]
fn an_enum_uses_the_table_of_the_shape_that_it_holds() {
    assert_eq!(Shape::Circle(CIRCLE).perimeter(), 10.0 * PI);
    assert_eq!(Shape::Rectangle(RECTANGLE).perimeter(), 10.0);
}
