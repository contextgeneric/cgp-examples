//! A service that imports a file of payments each night, one amount on a line. It refuses the file
//! at the first bad line, with an error that names the batch and the line, and leaves a log that an
//! operator can follow. The modules follow these steps:
//!
//! 1. [`plain`] has the import as ordinary functions, which pass the batch along and print.
//! 2. [`components`] has the types that an application chooses, and [`import`] has the same
//!    import over them. Its errors and log calls name neither a library nor the batch.
//! 3. [`functions`] reads an amount outside the module that defines it.
//! 4. [`providers`] adds the batch to each error and to each log line.
//! 5. [`contexts::NightlyImport`] chooses the types, `anyhow` for errors, and `tracing` for the
//!    log.
//!
//! The test in `tests/recording.rs` has an application of its own, whose log is a list that the
//! test reads.

pub mod components;
pub mod contexts;
pub mod functions;
pub mod import;
pub mod plain;
pub mod providers;
pub mod types;
