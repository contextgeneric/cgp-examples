//! Operations over shapes that are the variants of an enum, each sent to the implementation of the
//! variant that a value holds. No operation has a `match`. The modules follow these steps:
//!
//! 1. [`types`] has the shapes, and three enums over them.
//! 2. [`traits`] has operations that each shape implements by itself, and that
//!    `#[cgp_auto_dispatch]` gives to every enum of shapes.
//! 3. [`components`] has operations that a table wires: one that an application chooses for each
//!    shape, and one that each shape chooses for itself.
//! 4. [`contexts`] has two applications that calculate the area of a circle in different ways.

pub mod components;
pub mod contexts;
pub mod providers;
pub mod traits;
pub mod types;
