use cgp::core::field::impls::{CanDowncast, CanDowncastFields, CanUpcast};
use cgp::prelude::*;
use cgp_example_shapes::types::{Circle, Shape, ShapePlus, Triangle, TriangleOnly};

const CIRCLE: Circle = Circle { radius: 5.0 };

const TRIANGLE: Triangle = Triangle {
    base: 4.0,
    height: 3.0,
};

#[test]
fn a_shape_converts_into_an_enum_with_more_variants() {
    let wider = Shape::Circle(CIRCLE).upcast(PhantomData::<ShapePlus>);

    assert_eq!(wider, ShapePlus::Circle(CIRCLE));
}

#[test]
fn a_shape_converts_into_an_enum_with_fewer_variants_when_it_has_a_place_there() {
    let narrowed = ShapePlus::Circle(CIRCLE).downcast(PhantomData::<Shape>);

    assert_eq!(narrowed.ok(), Some(Shape::Circle(CIRCLE)));
}

/// The remainder of the first conversion has only the variants that were not tried yet, so the
/// second one covers them all and its `Err` holds no value.
#[test]
fn a_shape_without_a_place_goes_on_to_another_enum() {
    let Err(remainder) = ShapePlus::Triangle(TRIANGLE).downcast(PhantomData::<Shape>) else {
        panic!("`Shape` has no triangle");
    };

    let Ok(narrowed) = remainder.downcast_fields(PhantomData::<TriangleOnly>);

    assert_eq!(narrowed, TriangleOnly::Triangle(TRIANGLE));
}
