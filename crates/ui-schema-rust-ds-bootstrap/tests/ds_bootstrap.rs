//! The unit tests of `@ui-schema/ds-bootstrap`, translated to Rust: each assertion of the original's test files, with the test's
//! own steps before it, checks the same values with the same matcher.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
#![allow(unused_variables, unused_mut, unused_parens, unused_braces, unreachable_code, clippy::all)]
mod support;
use support::*;

/// getGridClasses › return type
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:7)
#[test]
fn create_map__grid_grid_line_7() {
    let test = "getGridClasses › return type (packages/ds-bootstrap/src/Grid/Grid.test.ts:7)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(port_call("js.Array.isArray", &[call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![])])?])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getGridClasses › array lengths
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:11)
#[test]
fn create_map__grid_grid_line_11() {
    let test = "getGridClasses › array lengths (packages/ds-bootstrap/src/Grid/Grid.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![("view", obj(vec![("sizeXs", n(1.0))]))])])?])?) })();
        expect("toHaveLength", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getGridClasses › array lengths
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:12)
#[test]
fn create_map__grid_grid_line_12() {
    let test = "getGridClasses › array lengths (packages/ds-bootstrap/src/Grid/Grid.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![("view", obj(vec![("sdjfsfjs", n(1.0))]))])])?])?) })();
        expect("toHaveLength", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getGridClasses › array lengths
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:13)
#[test]
fn create_map__grid_grid_line_13() {
    let test = "getGridClasses › array lengths (packages/ds-bootstrap/src/Grid/Grid.test.ts:13)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![("view", obj(vec![("sizeMd", n(2.0))]))])])?])?) })();
        expect("toHaveLength", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getGridClasses › array lengths
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:14)
#[test]
fn create_map__grid_grid_line_14() {
    let test = "getGridClasses › array lengths (packages/ds-bootstrap/src/Grid/Grid.test.ts:14)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![("view", obj(vec![("sizeXs", n(1.0)), ("sizeMd", n(2.0)), ("sizeSm", n(2.0)), ("sizeLg", n(2.0)), ("sizeXl", n(2.0))]))])])?])?) })();
        expect("toHaveLength", got, Some(n(5.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getGridClasses › array lengths
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:15)
#[test]
fn create_map__grid_grid_line_15() {
    let test = "getGridClasses › array lengths (packages/ds-bootstrap/src/Grid/Grid.test.ts:15)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![])])?])?) })();
        expect("toHaveLength", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getGridClasses › grid classes
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:19)
#[test]
fn create_map__grid_grid_line_19() {
    let test = "getGridClasses › grid classes (packages/ds-bootstrap/src/Grid/Grid.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![("view", obj(vec![("sizeXs", n(1.0))]))])])?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("col-1")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getGridClasses › grid classes
/// (packages/ds-bootstrap/src/Grid/Grid.test.ts:20)
#[test]
fn create_map__grid_grid_line_20() {
    let test = "getGridClasses › grid classes (packages/ds-bootstrap/src/Grid/Grid.test.ts:20)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("ds_bootstrap_src_Grid_Grid_getGridClasses", &[call("createMap_createMap", &[obj(vec![("view", obj(vec![("sizeXs", n(1.0)), ("sizeMd", n(2.0)), ("sizeSm", n(2.0)), ("sizeLg", n(2.0)), ("sizeXl", n(2.0))]))])])?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("col-1"), s("col-sm-2"), s("col-md-2"), s("col-lg-2"), s("col-xl-2")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}
