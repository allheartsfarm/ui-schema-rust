//! # ui-schema-rust: an unofficial Rust translation of UI Schema
//!
//! [UI Schema](https://github.com/ui-schema/ui-schema) by Michael Becker (bemit) is a set of TypeScript packages for
//! JSON Schema: JSON Pointer, schema helpers and a validator, and React form widgets. This crate is those packages
//! translated to Rust by a pipeline (source -> BPMN step models -> Rust), not by hand, at commit
//! `7c943fef9`. It is not an official UI Schema release.
//!
//! One module per original package: [`json_pointer`] (`@ui-schema/json-pointer`), [`ui_schema`] (`@ui-schema/ui-schema`), [`json_schema`] (`@ui-schema/json-schema`).
//! Functions keep the original's names in snake_case. Where the original's TypeScript type has a plain Rust form
//! (strings, numbers, booleans, keys, lists of those, callbacks) the function takes and returns it; everything
//! else is a [`Value`], the translated code's own value (JSON, `undefined`, functions and Immutable.js-style
//! collections).
//!
//! ```
//! use ui_schema_rust::json_pointer::{escape_pointer, pointer_to_key_seq};
//! use ui_schema_rust::Key;
//!
//! assert_eq!(escape_pointer("a/b~c").unwrap(), "a~1b~0c");
//! assert_eq!(pointer_to_key_seq("/foo/0").unwrap(), vec![Key::from("foo"), Key::from("0")]);
//! ```
//!
//! See README.md for how the crate is made, what is proven to match the original and what isn't yet.
#![allow(clippy::all)]

// README.md's examples run as doc tests, so the README can't drift from the code
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;

mod support;
pub use support::{Error, Key, Result, Value};
#[doc(hidden)]
pub use support::__translated;

pub mod json_pointer;
pub mod ui_schema;
pub mod json_schema;

// the translated code and the runtime it runs on (see README.md: "What is generated and what is hand-written")
#[doc(hidden)]
pub mod rt;
#[doc(hidden)]
pub mod adapters;
#[doc(hidden)]
pub mod bridge;
#[doc(hidden)]
pub mod model;
