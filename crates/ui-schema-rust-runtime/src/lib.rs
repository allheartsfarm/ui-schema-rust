//! # ui-schema-rust-runtime: the runtime the translated UI Schema crates run on
//!
//! JavaScript's value rules (numbers, UTF-16 strings, objects, errors), the libraries the originals import, written in
//! Rust (Immutable.js collections over imbl, JavaScript built-ins), the typed values the crates' APIs use, and the
//! registry their models join. Not used directly: depend on a translated crate instead.
#![allow(clippy::all)]
pub mod rt;
pub mod reads;
pub mod adapters;
pub mod bridge;
pub mod model;
pub mod support;
pub use support::{Error, Key, Result, Value};
