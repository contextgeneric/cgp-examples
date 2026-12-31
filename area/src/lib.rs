//! The area of several shapes, from one function over the fields of a shape to a component whose
//! providers compose. The modules follow these steps:
//!
//! 1. [`functions`] has one implementation of each operation, for every shape with its fields.
//! 2. [`components`] has one interface that each shape implements in its own way.
//! 3. [`providers`] has the implementations, and one that scales the area of any other.
//! 4. [`contexts`] has the shapes, each wired to its provider.

pub mod components;
pub mod contexts;
pub mod functions;
pub mod providers;
