//! The unit tests of `@ui-schema/json-schema`, translated to Rust: each assertion of the original's test files, with the test's
//! own steps before it, checks the same values with the same matcher.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
#![allow(unused_variables, unused_mut, unused_parens, unused_braces, unreachable_code, clippy::all)]
mod support;
use support::*;

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_168() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("lorem")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_169() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("lorem")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_1() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_2() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("pattern", s("^[A-Z]+$"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_3() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(5.0))]), obj(vec![("pattern", s("^[A-Z]+$"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_4() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(5.0))]), obj(vec![("pattern", s("^[A-Z]+$"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("maxLength", n(5.0))]), obj(vec![("pattern", s("^[A-Z]+$"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_5() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))]), obj(vec![("maxLength", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_6() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))]), obj(vec![("maxLength", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))]), obj(vec![("maxLength", n(10.0))]), obj(vec![("pattern", s("^[A-Z]+$"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_7() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:168)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))]), obj(vec![("maxLength", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM012X")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-applied › $# validator($schema, $value): $applied
/// (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)
#[test]
fn standard_validators__standardvalidators_standardvalidators_applied_line_8() {
    let test = "StandardValidators-applied › $# validator($schema, $value): $applied (packages/json-schema/src/StandardValidators/StandardValidators-applied.test.ts:169)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))]), obj(vec![("maxLength", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("LOREM012X")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("if", obj(vec![("maxLength", n(5.0))])), ("then", obj(vec![("pattern", s("^[A-Z]+$"))])), ("else", obj(vec![("pattern", s("^[A-Z0-9]+$"))]))]), obj(vec![("maxLength", n(10.0))]), obj(vec![("pattern", s("^[A-Z0-9]+$"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators-context › $# validator($schema, $value): $context
/// (packages/json-schema/src/StandardValidators/StandardValidators-context.test.ts:48)
#[test]
fn standard_validators__standardvalidators_standardvalidators_context_line_48() {
    let test = "StandardValidators-context › $# validator($schema, $value): $context (packages/json-schema/src/StandardValidators/StandardValidators-context.test.ts:48)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string"))])])?;
        let _ = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("lorem"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("context", obj(vec![]))])])?], false)?;
        let got: R = (|| -> R { Ok(obj(vec![])) })();
        expect("toStrictEqual", got, Some(obj(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_355() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("lorem")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_1() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(1.0)], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_2() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(1.0)], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_3() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("lorem")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_4() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("minLength", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("Lorem")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_5() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("minLength", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("L")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_6() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("minimum", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(2.0)], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_7() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("minimum", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(1.0)], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_8() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("not", obj(vec![("type", s("string"))]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("lorem")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_9() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("not", obj(vec![("type", s("string"))]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(1.0)], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_10() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-dependent-required.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_11() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-dependent-required.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_12() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-dependent-schemas.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_13() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-dependent-schemas.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_14() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-required.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_15() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-required.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_16() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-schemas.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_17() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/json-schema/src/StandardValidators/StandardValidators.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("tests/mocks")])?;
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("dependencies-schemas.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_validator = l_validator.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_18() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("unevaluatedProperties", V::Bool(false))]), obj(vec![("properties", obj(vec![("price", obj(vec![("type", s("number"))]))]))])])), ("unevaluatedProperties", V::Bool(false))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("A"))])) { call("createMap_createOrdered", &[obj(vec![("name", s("A"))])])? } else { obj(vec![("name", s("A"))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_19() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("unevaluatedProperties", V::Bool(false))]), obj(vec![("properties", obj(vec![("price", obj(vec![("type", s("number"))]))]))])])), ("unevaluatedProperties", V::Bool(false))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("A")), ("price", n(123.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("A")), ("price", n(123.0))])])? } else { obj(vec![("name", s("A")), ("price", n(123.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_20() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))])), ("price", obj(vec![("type", s("number"))]))])), ("unevaluatedProperties", V::Bool(false))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("A")), ("price", n(123.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("A")), ("price", n(123.0))])])? } else { obj(vec![("name", s("A")), ("price", n(123.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_21() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))])), ("price", obj(vec![("type", s("number"))]))])), ("unevaluatedProperties", V::Bool(false))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("A")), ("price", n(123.0)), ("x", V::Bool(true))])) { call("createMap_createOrdered", &[obj(vec![("name", s("A")), ("price", n(123.0)), ("x", V::Bool(true))])])? } else { obj(vec![("name", s("A")), ("price", n(123.0)), ("x", V::Bool(true))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_22() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("minProperties", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_23() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("minProperties", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe"))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe"))])])? } else { obj(vec![("name", s("John Doe"))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_24() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("maxProperties", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_25() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("maxProperties", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])) { call("createMap_createOrdered", &[obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))])])? } else { obj(vec![("name", s("John Doe")), ("credit_card", n(5555555555555555.0)), ("billing_address", s("555 Debtor's Lane"))]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_26() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![n(1.0), s("a"), n(2.0)])) { call("createMap_createOrdered", &[arr(vec![n(1.0), s("a"), n(2.0)])])? } else { arr(vec![n(1.0), s("a"), n(2.0)]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_27() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![s("a"), s("b"), s("c")])) { call("createMap_createOrdered", &[arr(vec![s("a"), s("b"), s("c")])])? } else { arr(vec![s("a"), s("b"), s("c")]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_28() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![n(1.0), s("a"), n(2.0), s("b"), n(3.0)])) { call("createMap_createOrdered", &[arr(vec![n(1.0), s("a"), n(2.0), s("b"), n(3.0)])])? } else { arr(vec![n(1.0), s("a"), n(2.0), s("b"), n(3.0)]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_29() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![n(1.0), s("a"), s("b"), s("c")])) { call("createMap_createOrdered", &[arr(vec![n(1.0), s("a"), s("b"), s("c")])])? } else { arr(vec![n(1.0), s("a"), s("b"), s("c")]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_30() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![n(1.0), s("a"), n(2.0)])) { call("createMap_createOrdered", &[arr(vec![n(1.0), s("a"), n(2.0)])])? } else { arr(vec![n(1.0), s("a"), n(2.0)]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_31() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![n(1.0), s("a"), n(2.0), s("b"), n(3.0)])) { call("createMap_createOrdered", &[arr(vec![n(1.0), s("a"), n(2.0), s("b"), n(3.0)])])? } else { arr(vec![n(1.0), s("a"), n(2.0), s("b"), n(3.0)]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_32() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(1.0)), ("maxContains", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![n(1.0), s("a"), n(2.0)])) { call("createMap_createOrdered", &[arr(vec![n(1.0), s("a"), n(2.0)])])? } else { arr(vec![n(1.0), s("a"), n(2.0)]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_33() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(1.0)), ("maxContains", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![s("a"), s("b"), s("c")])) { call("createMap_createOrdered", &[arr(vec![s("a"), s("b"), s("c")])])? } else { arr(vec![s("a"), s("b"), s("c")]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StandardValidators › $# validator($schema, $value): $expected
/// (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)
#[test]
fn standard_validators__standardvalidators_standardvalidators_line_34() {
    let test = "StandardValidators › $# validator($schema, $value): $expected (packages/json-schema/src/StandardValidators/StandardValidators.test.ts:355)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(1.0)), ("maxContains", n(2.0))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&arr(vec![n(1.0), n(2.0), n(3.0)])) { call("createMap_createOrdered", &[arr(vec![n(1.0), n(2.0), n(3.0)])])? } else { arr(vec![n(1.0), n(2.0), n(3.0)]) })], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toStrictEqual", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator
/// (packages/json-schema/src/Validator/Validator.test.ts:12)
#[test]
fn validator__validator_validator_line_12() {
    let test = "Validator › Validator (packages/json-schema/src/Validator/Validator.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_validator.clone(), &s("validateValue"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator
/// (packages/json-schema/src/Validator/Validator.test.ts:13)
#[test]
fn validator__validator_validator_line_13() {
    let test = "Validator › Validator (packages/json-schema/src/Validator/Validator.test.ts:13)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![])])?;
        let got: R = (|| -> R { Ok(get_key(&l_validator.clone(), &s("validateValue"), false)?) })();
        expect("toBeInstanceOf", got, Some(port_value("js.Function")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator
/// (packages/json-schema/src/Validator/Validator.test.ts:14)
#[test]
fn validator__validator_validator_line_14() {
    let test = "Validator › Validator (packages/json-schema/src/Validator/Validator.test.ts:14)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![])])?;
        let got: R = (|| -> R { Ok(get_key(&l_validator.clone(), &s("validate"), false)?) })();
        expect("toBeInstanceOf", got, Some(port_value("js.Function")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister non-type handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:26)
#[test]
fn create_register__validator_validator_line_26() {
    let test = "Validator › createRegister non-type handlers (packages/json-schema/src/Validator/Validator.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_register.clone(), &s("valueHandlers"), false)?, &s("size"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister non-type handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:27)
#[test]
fn create_register__validator_validator_line_27() {
    let test = "Validator › createRegister non-type handlers (packages/json-schema/src/Validator/Validator.test.ts:27)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_register.clone(), &s("handlers"), false)?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister type handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:40)
#[test]
fn create_register__validator_validator_line_40() {
    let test = "Validator › createRegister type handlers (packages/json-schema/src/Validator/Validator.test.ts:40)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_register.clone(), &s("valueHandlers"), false)?, &s("size"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister type handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:41)
#[test]
fn create_register__validator_validator_line_41() {
    let test = "Validator › createRegister type handlers (packages/json-schema/src/Validator/Validator.test.ts:41)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_register.clone(), &s("valueHandlers"), false)?, "has", &[s("string")], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister type handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:42)
#[test]
fn create_register__validator_validator_line_42() {
    let test = "Validator › createRegister type handlers (packages/json-schema/src/Validator/Validator.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&method_of(&get_key(&l_register.clone(), &s("valueHandlers"), false)?, "get", &[s("string")], false)?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister type handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:43)
#[test]
fn create_register__validator_validator_line_43() {
    let test = "Validator › createRegister type handlers (packages/json-schema/src/Validator/Validator.test.ts:43)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_register.clone(), &s("handlers"), false)?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister mixed handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:61)
#[test]
fn create_register__validator_validator_line_61() {
    let test = "Validator › createRegister mixed handlers (packages/json-schema/src/Validator/Validator.test.ts:61)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_register.clone(), &s("valueHandlers"), false)?, &s("size"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister mixed handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:62)
#[test]
fn create_register__validator_validator_line_62() {
    let test = "Validator › createRegister mixed handlers (packages/json-schema/src/Validator/Validator.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_register.clone(), &s("valueHandlers"), false)?, "has", &[s("string")], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister mixed handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:63)
#[test]
fn create_register__validator_validator_line_63() {
    let test = "Validator › createRegister mixed handlers (packages/json-schema/src/Validator/Validator.test.ts:63)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&method_of(&get_key(&l_register.clone(), &s("valueHandlers"), false)?, "get", &[s("string")], false)?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister mixed handlers
/// (packages/json-schema/src/Validator/Validator.test.ts:64)
#[test]
fn create_register__validator_validator_line_64() {
    let test = "Validator › createRegister mixed handlers (packages/json-schema/src/Validator/Validator.test.ts:64)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_register.clone(), &s("handlers"), false)?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister overwrite handler
/// (packages/json-schema/src/Validator/Validator.test.ts:83)
#[test]
fn create_register__validator_validator_line_83() {
    let test = "Validator › createRegister overwrite handler (packages/json-schema/src/Validator/Validator.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("id", s("string")), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("id", s("string")), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_register.clone(), &s("handlers"), false)?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › createRegister debug
/// (packages/json-schema/src/Validator/Validator.test.ts:121)
#[test]
fn create_register__validator_validator_line_121() {
    let test = "Validator › createRegister debug (packages/json-schema/src/Validator/Validator.test.ts:121)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_register: V = call("Validator_createRegister", &[arr(vec![obj(vec![("types", arr(vec![s("string")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("types", arr(vec![s("object")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })]), obj(vec![("types", arr(vec![s("object"), s("array")])), ("validate", { lambda(move |args: &[V]| -> R { Ok(V::Undef) }) })])])])?;
        let got: R = (|| -> R { Ok(port_call("js.JSON.stringify", &[l_register.clone()])?) })();
        expect("toBe", got, Some(port_call("js.JSON.stringify", &[obj(vec![("valueHandlers", obj(vec![("string", arr(vec![s("[Validator Function 0]")])), ("object", arr(vec![s("[Validator Function 2]"), s("[Validator Function 3]")])), ("array", arr(vec![s("[Validator Function 3]")]))])), ("handlers", arr(vec![s("[Validator Function 1]")]))])])?), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator validate simple
/// (packages/json-schema/src/Validator/Validator.test.ts:146)
#[test]
fn validator__validator_validator_line_146() {
    let test = "Validator › Validator validate simple (packages/json-schema/src/Validator/Validator.test.ts:146)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); let l_value: V = arg(args, 1); let l_params: V = arg(args, 2); Ok({ let l_type: V = method_of(&l_schema.clone(), "get", &[s("type")], false)?; (if rt::truthy(&op("!", &[l_type.clone()])?) { V::Undef } else { (if rt::truthy(&op("!==", &[op("typeof", &[l_value.clone()])?, l_type.clone()])?) { { let _ = method_of(&get_key(&l_params.clone(), &s("output"), false)?, "addError", &[s("invalid-type")], false)?; V::Undef } } else { V::Undef }) }) }) }) })])])])?;
        let l_result1: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let got: R = (|| -> R { Ok(l_result1.clone()) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator validate simple
/// (packages/json-schema/src/Validator/Validator.test.ts:147)
#[test]
fn validator__validator_validator_line_147() {
    let test = "Validator › Validator validate simple (packages/json-schema/src/Validator/Validator.test.ts:147)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); let l_value: V = arg(args, 1); let l_params: V = arg(args, 2); Ok({ let l_type: V = method_of(&l_schema.clone(), "get", &[s("type")], false)?; (if rt::truthy(&op("!", &[l_type.clone()])?) { V::Undef } else { (if rt::truthy(&op("!==", &[op("typeof", &[l_value.clone()])?, l_type.clone()])?) { { let _ = method_of(&get_key(&l_params.clone(), &s("output"), false)?, "addError", &[s("invalid-type")], false)?; V::Undef } } else { V::Undef }) }) }) }) })])])])?;
        let l_result1: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_validator.clone(), &s("validateValue"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator validate simple
/// (packages/json-schema/src/Validator/Validator.test.ts:156)
#[test]
fn validator__validator_validator_line_156() {
    let test = "Validator › Validator validate simple (packages/json-schema/src/Validator/Validator.test.ts:156)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); let l_value: V = arg(args, 1); let l_params: V = arg(args, 2); Ok({ let l_type: V = method_of(&l_schema.clone(), "get", &[s("type")], false)?; (if rt::truthy(&op("!", &[l_type.clone()])?) { V::Undef } else { (if rt::truthy(&op("!==", &[op("typeof", &[l_value.clone()])?, l_type.clone()])?) { { let _ = method_of(&get_key(&l_params.clone(), &s("output"), false)?, "addError", &[s("invalid-type")], false)?; V::Undef } } else { V::Undef }) }) }) }) })])])])?;
        let l_result1: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let l_result2: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, n(12.0)], false)?;
        let got: R = (|| -> R { Ok(l_result2.clone()) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator validate simple
/// (packages/json-schema/src/Validator/Validator.test.ts:157)
#[test]
fn validator__validator_validator_line_157() {
    let test = "Validator › Validator validate simple (packages/json-schema/src/Validator/Validator.test.ts:157)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); let l_value: V = arg(args, 1); let l_params: V = arg(args, 2); Ok({ let l_type: V = method_of(&l_schema.clone(), "get", &[s("type")], false)?; (if rt::truthy(&op("!", &[l_type.clone()])?) { V::Undef } else { (if rt::truthy(&op("!==", &[op("typeof", &[l_value.clone()])?, l_type.clone()])?) { { let _ = method_of(&get_key(&l_params.clone(), &s("output"), false)?, "addError", &[s("invalid-type")], false)?; V::Undef } } else { V::Undef }) }) }) }) })])])])?;
        let l_result1: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let l_result2: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, n(12.0)], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_validator.clone(), &s("validateValue"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("error", s("invalid-type"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator validate simple
/// (packages/json-schema/src/Validator/Validator.test.ts:166)
#[test]
fn validator__validator_validator_line_166() {
    let test = "Validator › Validator validate simple (packages/json-schema/src/Validator/Validator.test.ts:166)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); let l_value: V = arg(args, 1); let l_params: V = arg(args, 2); Ok({ let l_type: V = method_of(&l_schema.clone(), "get", &[s("type")], false)?; (if rt::truthy(&op("!", &[l_type.clone()])?) { V::Undef } else { (if rt::truthy(&op("!==", &[op("typeof", &[l_value.clone()])?, l_type.clone()])?) { { let _ = method_of(&get_key(&l_params.clone(), &s("output"), false)?, "addError", &[s("invalid-type")], false)?; V::Undef } } else { V::Undef }) }) }) }) })])])])?;
        let l_result1: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let l_result2: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, n(12.0)], false)?;
        let l_result3: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let got: R = (|| -> R { Ok(l_result3.clone()) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// Validator › Validator validate simple
/// (packages/json-schema/src/Validator/Validator.test.ts:167)
#[test]
fn validator__validator_validator_line_167() {
    let test = "Validator › Validator validate simple (packages/json-schema/src/Validator/Validator.test.ts:167)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[arr(vec![obj(vec![("validate", { lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); let l_value: V = arg(args, 1); let l_params: V = arg(args, 2); Ok({ let l_type: V = method_of(&l_schema.clone(), "get", &[s("type")], false)?; (if rt::truthy(&op("!", &[l_type.clone()])?) { V::Undef } else { (if rt::truthy(&op("!==", &[op("typeof", &[l_value.clone()])?, l_type.clone()])?) { { let _ = method_of(&get_key(&l_params.clone(), &s("output"), false)?, "addError", &[s("invalid-type")], false)?; V::Undef } } else { V::Undef }) }) }) }) })])])])?;
        let l_result1: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let l_result2: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, n(12.0)], false)?;
        let l_result3: V = method_of(&l_validator.clone(), "validateValue", &[port_call("immutable.Map", &[obj(vec![("type", s("string"))])])?, s("lorem")], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_validator.clone(), &s("validateValue"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_50() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[s("lorem")])?) })();
        expect("toStrictEqual", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_1() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[n(1.0)])?) })();
        expect("toStrictEqual", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_2() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[V::Bool(true)])?) })();
        expect("toStrictEqual", got, Some(s("boolean")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_3() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[obj(vec![])])?) })();
        expect("toStrictEqual", got, Some(s("object")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_4() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[arr(vec![])])?) })();
        expect("toStrictEqual", got, Some(s("array")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_5() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[port_call("immutable.Map", &[obj(vec![])])?])?) })();
        expect("toStrictEqual", got, Some(s("object")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_6() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[port_call("immutable.OrderedMap", &[obj(vec![])])?])?) })();
        expect("toStrictEqual", got, Some(s("object")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_7() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[invoke(&port_call("immutable.Record", &[obj(vec![])])?, &[obj(vec![])])?])?) })();
        expect("toStrictEqual", got, Some(s("object")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_8() {
    let test = "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("getValueType_getValueType", &[port_call("immutable.List", &[arr(vec![])])?])?) })();
        expect("toStrictEqual", got, Some(s("array")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_1153() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("$defs", obj(vec![("string", obj(vec![("type", s("string"))])), ("email", obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))]))])), ("$ref", s("#/$defs/email")), ("format", s("email"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s(""), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_1154() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("$defs", obj(vec![("string", obj(vec![("type", s("string"))])), ("email", obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))]))])), ("$ref", s("#/$defs/email")), ("format", s("email"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s(""), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))]), obj(vec![("type", s("string"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_1159() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("$defs", obj(vec![("string", obj(vec![("type", s("string"))])), ("email", obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))]))])), ("$ref", s("#/$defs/email")), ("format", s("email"))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s(""), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("$defs", obj(vec![("email", obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))])), ("string", obj(vec![("type", s("string"))]))])), ("$ref", s("#/$defs/email")), ("format", s("email")), ("title", s("E-Mail")), ("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_1() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))])), ("age", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))])])? } else { obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_2() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))])), ("age", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))])])? } else { obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))])), ("age", obj(vec![("type", s("number"))]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_3() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))])), ("age", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))])])? } else { obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))])]))])), ("age", obj(vec![("type", s("number"))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_4() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("if", obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))]))]))])), ("then", obj(vec![("properties", obj(vec![("name", obj(vec![("maxLength", n(10.0))]))]))])), ("else", obj(vec![("properties", obj(vec![("name", obj(vec![("pattern", s("^[A-Z]+$"))]))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("LOREM IPSUM"))])])? } else { obj(vec![("name", s("LOREM IPSUM"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_5() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("if", obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))]))]))])), ("then", obj(vec![("properties", obj(vec![("name", obj(vec![("maxLength", n(10.0))]))]))])), ("else", obj(vec![("properties", obj(vec![("name", obj(vec![("pattern", s("^[A-Z]+$"))]))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("LOREM IPSUM"))])])? } else { obj(vec![("name", s("LOREM IPSUM"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("if", obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))]))]))])), ("then", obj(vec![("properties", obj(vec![("name", obj(vec![("maxLength", n(10.0))]))]))])), ("else", obj(vec![("properties", obj(vec![("name", obj(vec![("pattern", s("^[A-Z]+$"))]))]))]))]), obj(vec![("properties", obj(vec![("name", obj(vec![("maxLength", n(10.0))]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_6() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("if", obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))]))]))])), ("then", obj(vec![("properties", obj(vec![("name", obj(vec![("maxLength", n(10.0))]))]))])), ("else", obj(vec![("properties", obj(vec![("name", obj(vec![("pattern", s("^[A-Z]+$"))]))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("LOREM IPSUM"))])])? } else { obj(vec![("name", s("LOREM IPSUM"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(10.0))])]))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_7() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("prop1", obj(vec![("type", s("string"))])), ("prop2", obj(vec![("type", s("string"))])), ("prop3", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("required", arr(vec![s("prop1")]))]), obj(vec![("required", arr(vec![s("prop2"), s("prop3")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))])])? } else { obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_8() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("prop1", obj(vec![("type", s("string"))])), ("prop2", obj(vec![("type", s("string"))])), ("prop3", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("required", arr(vec![s("prop1")]))]), obj(vec![("required", arr(vec![s("prop2"), s("prop3")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))])])? } else { obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("required", arr(vec![s("prop1")]))]), obj(vec![("required", arr(vec![s("prop2"), s("prop3")]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_9() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("prop1", obj(vec![("type", s("string"))])), ("prop2", obj(vec![("type", s("string"))])), ("prop3", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("required", arr(vec![s("prop1")]))]), obj(vec![("required", arr(vec![s("prop2"), s("prop3")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))])])? } else { obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("prop1", obj(vec![("type", s("string"))])), ("prop2", obj(vec![("type", s("string"))])), ("prop3", obj(vec![("type", s("string"))]))])), ("required", arr(vec![s("prop1"), s("prop2"), s("prop3")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_10() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^N_", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin")), ("N_id", n(1.0))])])? } else { obj(vec![("S_user", s("admin")), ("N_id", n(1.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_11() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^N_", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin")), ("N_id", n(1.0))])])? } else { obj(vec![("S_user", s("admin")), ("N_id", n(1.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^N_", obj(vec![("type", s("number"))]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_12() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^N_", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin")), ("N_id", n(1.0))])])? } else { obj(vec![("S_user", s("admin")), ("N_id", n(1.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))])), ("^N_", obj(vec![("type", s("number"))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_13() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("minLength", n(5.0))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin"))])])? } else { obj(vec![("S_user", s("admin"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_14() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("minLength", n(5.0))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin"))])])? } else { obj(vec![("S_user", s("admin"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("minLength", n(5.0))]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_15() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("minLength", n(5.0))]))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin"))])])? } else { obj(vec![("S_user", s("admin"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))])]))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_16() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("additionalProperties", V::Bool(false))]), obj(vec![("additionalProperties", obj(vec![("type", s("string"))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("test"))])])? } else { obj(vec![("prop1", s("test"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_17() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("additionalProperties", V::Bool(false))]), obj(vec![("additionalProperties", obj(vec![("type", s("string"))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("test"))])])? } else { obj(vec![("prop1", s("test"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("additionalProperties", V::Bool(false))]), obj(vec![("additionalProperties", obj(vec![("type", s("string"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_18() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("additionalProperties", V::Bool(false))]), obj(vec![("additionalProperties", obj(vec![("type", s("string"))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("test"))])])? } else { obj(vec![("prop1", s("test"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_19() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))])), ("allOf", arr(vec![obj(vec![("additionalProperties", obj(vec![("minimum", n(0.0))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", n(10.0))])])? } else { obj(vec![("prop1", n(10.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_20() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))])), ("allOf", arr(vec![obj(vec![("additionalProperties", obj(vec![("minimum", n(0.0))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", n(10.0))])])? } else { obj(vec![("prop1", n(10.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("additionalProperties", obj(vec![("minimum", n(0.0))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_21() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))])), ("allOf", arr(vec![obj(vec![("additionalProperties", obj(vec![("minimum", n(0.0))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", n(10.0))])])? } else { obj(vec![("prop1", n(10.0))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("allOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("minimum", n(0.0))])]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_22() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("string"))]))]), obj(vec![("items", obj(vec![("minLength", n(2.0))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("ab"), s("cd")])])? } else { arr(vec![s("ab"), s("cd")]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_23() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("string"))]))]), obj(vec![("items", obj(vec![("minLength", n(2.0))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("ab"), s("cd")])])? } else { arr(vec![s("ab"), s("cd")]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("items", obj(vec![("type", s("string"))]))]), obj(vec![("items", obj(vec![("minLength", n(2.0))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_24() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("string"))]))]), obj(vec![("items", obj(vec![("minLength", n(2.0))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("ab"), s("cd")])])? } else { arr(vec![s("ab"), s("cd")]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", obj(vec![("allOf", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("minLength", n(2.0))])]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_25() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("minItems", n(1.0))]), obj(vec![("maxItems", n(2.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), s("b")])])? } else { arr(vec![s("a"), s("b")]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_26() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("minItems", n(1.0))]), obj(vec![("maxItems", n(2.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), s("b")])])? } else { arr(vec![s("a"), s("b")]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("minItems", n(1.0))]), obj(vec![("maxItems", n(2.0))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_27() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("minItems", n(1.0))]), obj(vec![("maxItems", n(2.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), s("b")])])? } else { arr(vec![s("a"), s("b")]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("minItems", n(1.0)), ("maxItems", n(2.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_28() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("number"))]))]), obj(vec![("uniqueItems", V::Bool(true))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![n(1.0), n(2.0), n(3.0)])])? } else { arr(vec![n(1.0), n(2.0), n(3.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_29() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("number"))]))]), obj(vec![("uniqueItems", V::Bool(true))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![n(1.0), n(2.0), n(3.0)])])? } else { arr(vec![n(1.0), n(2.0), n(3.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("items", obj(vec![("type", s("number"))]))]), obj(vec![("uniqueItems", V::Bool(true))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_30() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("number"))]))]), obj(vec![("uniqueItems", V::Bool(true))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![n(1.0), n(2.0), n(3.0)])])? } else { arr(vec![n(1.0), n(2.0), n(3.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", obj(vec![("type", s("number"))])), ("uniqueItems", V::Bool(true))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_31() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("enum", arr(vec![s("a"), s("b"), s("c")]))]), obj(vec![("enum", arr(vec![s("c"), s("d"), s("e")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("d"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_32() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("enum", arr(vec![s("a"), s("b"), s("c")]))]), obj(vec![("enum", arr(vec![s("c"), s("d"), s("e")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("d"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("enum", arr(vec![s("a"), s("b"), s("c")]))]), obj(vec![("enum", arr(vec![s("c"), s("d"), s("e")]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_33() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("enum", arr(vec![s("a"), s("b"), s("c")]))]), obj(vec![("enum", arr(vec![s("c"), s("d"), s("e")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("d"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("enum", arr(vec![s("c")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_34() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("const", s("a"))]), obj(vec![("const", s("b"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_35() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("const", s("a"))]), obj(vec![("const", s("b"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("const", s("a"))]), obj(vec![("const", s("b"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_36() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("const", s("a"))]), obj(vec![("const", s("b"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("const", s("b"))])])), ("const", s("a"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_37() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("const", obj(vec![("id", s("_id"))]))]), obj(vec![("const", obj(vec![("id", s("_id"))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("id", s("_id"))])])? } else { obj(vec![("id", s("_id"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_38() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("const", obj(vec![("id", s("_id"))]))]), obj(vec![("const", obj(vec![("id", s("_id"))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("id", s("_id"))])])? } else { obj(vec![("id", s("_id"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("const", obj(vec![("id", s("_id"))]))]), obj(vec![("const", obj(vec![("id", s("_id"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_39() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("const", obj(vec![("id", s("_id"))]))]), obj(vec![("const", obj(vec![("id", s("_id"))]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("id", s("_id"))])])? } else { obj(vec![("id", s("_id"))]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("const", obj(vec![("id", s("_id"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_40() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(6.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_41() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(6.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_42() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(6.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(6.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_43() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("minimum", n(5.0))]), obj(vec![("minimum", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_44() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("minimum", n(5.0))]), obj(vec![("minimum", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("minimum", n(5.0))]), obj(vec![("minimum", n(10.0))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_45() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("minimum", n(5.0))]), obj(vec![("minimum", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("minimum", n(10.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_46() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("minimum", n(5.0)), ("allOf", arr(vec![obj(vec![("minimum", V::Null)])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_47() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("minimum", n(5.0)), ("allOf", arr(vec![obj(vec![("minimum", V::Null)])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("minimum", V::Null)])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_48() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("minimum", n(5.0)), ("allOf", arr(vec![obj(vec![("minimum", V::Null)])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("minimum", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_49() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("maximum", n(50.0)), ("allOf", arr(vec![obj(vec![("maximum", V::Null)])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_50() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("maximum", n(50.0)), ("allOf", arr(vec![obj(vec![("maximum", V::Null)])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("maximum", V::Null)])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_51() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("maximum", n(50.0)), ("allOf", arr(vec![obj(vec![("maximum", V::Null)])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(10.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("maximum", n(50.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_52() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("maximum", n(10.0))]), obj(vec![("maximum", n(5.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(5.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_53() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("maximum", n(10.0))]), obj(vec![("maximum", n(5.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(5.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("maximum", n(10.0))]), obj(vec![("maximum", n(5.0))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_54() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("maximum", n(10.0))]), obj(vec![("maximum", n(5.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(5.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("maximum", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_55() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("minLength", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("0123456789"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_56() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("minLength", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("0123456789"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("minLength", n(10.0))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_57() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("minLength", n(10.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("0123456789"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("minLength", n(10.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_58() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(10.0))]), obj(vec![("maxLength", n(5.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("01234"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_59() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(10.0))]), obj(vec![("maxLength", n(5.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("01234"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("maxLength", n(10.0))]), obj(vec![("maxLength", n(5.0))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_60() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(10.0))]), obj(vec![("maxLength", n(5.0))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("01234"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("maxLength", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_61() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_62() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("type", s("array"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_63() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_64() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_65() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("type", s("array"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_66() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_67() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("array"), s("null")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_68() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("array"), s("null")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("type", arr(vec![s("array"), s("null")]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_69() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("array"), s("null")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) }), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_70() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string"), s("number")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_71() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string"), s("number")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("type", arr(vec![s("string"), s("number")]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_72() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string"), s("number")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("string"), s("number")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_73() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_74() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("type", s("number"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_75() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_76() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("boolean"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_77() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("boolean"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("boolean"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_78() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("boolean"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_79() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("array")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_80() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("array")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("type", arr(vec![s("string")]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_81() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("array")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string")]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("a"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("array")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_82() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("title", s("Old Title"))]), obj(vec![("title", s("New Title"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("any value"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_83() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("title", s("Old Title"))]), obj(vec![("title", s("New Title"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("any value"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("title", s("Old Title"))]), obj(vec![("title", s("New Title"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_84() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("title", s("Old Title"))]), obj(vec![("title", s("New Title"))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("any value"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("title", s("New Title"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_85() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("special"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_86() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("special"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])]))]), obj(vec![("minLength", n(5.0))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_87() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("special"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])])), ("minLength", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_88() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("pattern", s("^s"))])])), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("special"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_89() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("pattern", s("^s"))])])), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("special"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))]), obj(vec![("const", s("special"))]), obj(vec![("pattern", s("^s"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_90() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("pattern", s("^s"))])])), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), s("special"), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("pattern", s("^s"))])]))]), obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))])])), ("const", s("special")), ("pattern", s("^s"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_91() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(4.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_92() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(4.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_93() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(4.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_94() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("maximum", n(5.0))])])), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(4.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_95() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("maximum", n(5.0))])])), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(4.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_96() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("maximum", n(5.0))])])), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(4.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("maximum", n(5.0))])]))]), obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_97() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.25))]), obj(vec![("multipleOf", n(0.5))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_98() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.25))]), obj(vec![("multipleOf", n(0.5))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("multipleOf", n(0.25))]), obj(vec![("multipleOf", n(0.5))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_99() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.25))]), obj(vec![("multipleOf", n(0.5))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(0.5))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_100() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.02)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.03))]), obj(vec![("multipleOf", n(0.05))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(0.3), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_101() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.02)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.03))]), obj(vec![("multipleOf", n(0.05))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(0.3), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("multipleOf", n(0.03))]), obj(vec![("multipleOf", n(0.05))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_102() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.02)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.03))]), obj(vec![("multipleOf", n(0.05))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(0.3), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(0.3))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_103() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1153)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.2)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.5))]), obj(vec![("multipleOf", n(0.25))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(2.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_res.clone(), &s("valid"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_104() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1154)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.2)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.5))]), obj(vec![("multipleOf", n(0.25))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(2.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_res.clone(), &s("applied"), false)?, "map", &[{ let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); let l_res = l_res.clone(); lambda(move |args: &[V]| -> R { let l_s: V = arg(args, 0); Ok(method_of(&l_s.clone(), "toJS", &[], false)?) }) }], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("multipleOf", n(0.5))]), obj(vec![("multipleOf", n(0.25))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validator.validate : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_105() {
    let test = "ValidatorPlugin-applied › $# validator.validate : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1159)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.2)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.5))]), obj(vec![("multipleOf", n(0.25))])]))])])?;
        let l_res: V = method_of(&l_validator.clone(), "validate", &[l_schema.clone(), n(2.0), op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?)])])?], false)?;
        let l_applicableSchema: V = call("ValidatorPlugin_mergeSchemas", &spread_args(&op("[...]", &[arr(vec![l_schema.clone()]), { let t = get_key(&l_res.clone(), &s("applied"), false)?; if rt::truthy(&t) { t } else { arr(vec![]) } }])?)?)?;
        let got: R = (|| -> R { Ok(method_of(&l_applicableSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(1.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_1191() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("$defs", obj(vec![("string", obj(vec![("type", s("string"))])), ("email", obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))]))])), ("$ref", s("#/$defs/email")), ("format", s("email"))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_1194() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("$defs", obj(vec![("string", obj(vec![("type", s("string"))])), ("email", obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))]))])), ("$ref", s("#/$defs/email")), ("format", s("email"))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("$defs", obj(vec![("email", obj(vec![("$ref", s("#/$defs/string")), ("title", s("E-Mail"))])), ("string", obj(vec![("type", s("string"))]))])), ("$ref", s("#/$defs/email")), ("format", s("email")), ("title", s("E-Mail")), ("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_106() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))])), ("age", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))])])? } else { obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_107() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))])), ("age", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))])])? } else { obj(vec![("name", s("lorem ipsum")), ("age", n(33.0))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))])]))])), ("age", obj(vec![("type", s("number"))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_108() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("if", obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))]))]))])), ("then", obj(vec![("properties", obj(vec![("name", obj(vec![("maxLength", n(10.0))]))]))])), ("else", obj(vec![("properties", obj(vec![("name", obj(vec![("pattern", s("^[A-Z]+$"))]))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("LOREM IPSUM"))])])? } else { obj(vec![("name", s("LOREM IPSUM"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_109() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("if", obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0))]))]))])), ("then", obj(vec![("properties", obj(vec![("name", obj(vec![("maxLength", n(10.0))]))]))])), ("else", obj(vec![("properties", obj(vec![("name", obj(vec![("pattern", s("^[A-Z]+$"))]))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("name", s("LOREM IPSUM"))])])? } else { obj(vec![("name", s("LOREM IPSUM"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(10.0))])]))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_110() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("prop1", obj(vec![("type", s("string"))])), ("prop2", obj(vec![("type", s("string"))])), ("prop3", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("required", arr(vec![s("prop1")]))]), obj(vec![("required", arr(vec![s("prop2"), s("prop3")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))])])? } else { obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_111() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("prop1", obj(vec![("type", s("string"))])), ("prop2", obj(vec![("type", s("string"))])), ("prop3", obj(vec![("type", s("string"))]))])), ("allOf", arr(vec![obj(vec![("required", arr(vec![s("prop1")]))]), obj(vec![("required", arr(vec![s("prop2"), s("prop3")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))])])? } else { obj(vec![("prop1", s("a")), ("prop2", s("b")), ("prop3", s("c"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("prop1", obj(vec![("type", s("string"))])), ("prop2", obj(vec![("type", s("string"))])), ("prop3", obj(vec![("type", s("string"))]))])), ("required", arr(vec![s("prop1"), s("prop2"), s("prop3")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_112() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^N_", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin")), ("N_id", n(1.0))])])? } else { obj(vec![("S_user", s("admin")), ("N_id", n(1.0))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_113() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^N_", obj(vec![("type", s("number"))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin")), ("N_id", n(1.0))])])? } else { obj(vec![("S_user", s("admin")), ("N_id", n(1.0))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))])), ("^N_", obj(vec![("type", s("number"))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_114() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("minLength", n(5.0))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin"))])])? } else { obj(vec![("S_user", s("admin"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_115() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))]))]), obj(vec![("patternProperties", obj(vec![("^S_", obj(vec![("minLength", n(5.0))]))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("S_user", s("admin"))])])? } else { obj(vec![("S_user", s("admin"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))])]))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_116() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("additionalProperties", V::Bool(false))]), obj(vec![("additionalProperties", obj(vec![("type", s("string"))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("test"))])])? } else { obj(vec![("prop1", s("test"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_117() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("additionalProperties", V::Bool(false))]), obj(vec![("additionalProperties", obj(vec![("type", s("string"))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", s("test"))])])? } else { obj(vec![("prop1", s("test"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_118() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))])), ("allOf", arr(vec![obj(vec![("additionalProperties", obj(vec![("minimum", n(0.0))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", n(10.0))])])? } else { obj(vec![("prop1", n(10.0))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_119() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))])), ("allOf", arr(vec![obj(vec![("additionalProperties", obj(vec![("minimum", n(0.0))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("prop1", n(10.0))])])? } else { obj(vec![("prop1", n(10.0))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("allOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("minimum", n(0.0))])]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_120() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("string"))]))]), obj(vec![("items", obj(vec![("minLength", n(2.0))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("ab"), s("cd")])])? } else { arr(vec![s("ab"), s("cd")]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_121() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("string"))]))]), obj(vec![("items", obj(vec![("minLength", n(2.0))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("ab"), s("cd")])])? } else { arr(vec![s("ab"), s("cd")]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", obj(vec![("allOf", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("minLength", n(2.0))])]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_122() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("minItems", n(1.0))]), obj(vec![("maxItems", n(2.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), s("b")])])? } else { arr(vec![s("a"), s("b")]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_123() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("minItems", n(1.0))]), obj(vec![("maxItems", n(2.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), s("b")])])? } else { arr(vec![s("a"), s("b")]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("minItems", n(1.0)), ("maxItems", n(2.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_124() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("number"))]))]), obj(vec![("uniqueItems", V::Bool(true))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![n(1.0), n(2.0), n(3.0)])])? } else { arr(vec![n(1.0), n(2.0), n(3.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_125() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("number"))]))]), obj(vec![("uniqueItems", V::Bool(true))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![n(1.0), n(2.0), n(3.0)])])? } else { arr(vec![n(1.0), n(2.0), n(3.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", obj(vec![("type", s("number"))])), ("uniqueItems", V::Bool(true))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_126() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("enum", arr(vec![s("a"), s("b"), s("c")]))]), obj(vec![("enum", arr(vec![s("c"), s("d"), s("e")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("d")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_127() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("enum", arr(vec![s("a"), s("b"), s("c")]))]), obj(vec![("enum", arr(vec![s("c"), s("d"), s("e")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("d")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("enum", arr(vec![s("c")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_128() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("const", s("a"))]), obj(vec![("const", s("b"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_129() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("const", s("a"))]), obj(vec![("const", s("b"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("const", s("b"))])])), ("const", s("a"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_130() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("const", obj(vec![("id", s("_id"))]))]), obj(vec![("const", obj(vec![("id", s("_id"))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("id", s("_id"))])])? } else { obj(vec![("id", s("_id"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_131() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("const", obj(vec![("id", s("_id"))]))]), obj(vec![("const", obj(vec![("id", s("_id"))]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[obj(vec![("id", s("_id"))])])? } else { obj(vec![("id", s("_id"))]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("const", obj(vec![("id", s("_id"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_132() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(6.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_133() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(6.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(6.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_134() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("minimum", n(5.0))]), obj(vec![("minimum", n(10.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(10.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_135() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("minimum", n(5.0))]), obj(vec![("minimum", n(10.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(10.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("minimum", n(10.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_136() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("minimum", n(5.0)), ("allOf", arr(vec![obj(vec![("minimum", V::Null)])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(10.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_137() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("minimum", n(5.0)), ("allOf", arr(vec![obj(vec![("minimum", V::Null)])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(10.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("minimum", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_138() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("maximum", n(50.0)), ("allOf", arr(vec![obj(vec![("maximum", V::Null)])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(10.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_139() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("maximum", n(50.0)), ("allOf", arr(vec![obj(vec![("maximum", V::Null)])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(10.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("maximum", n(50.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_140() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("maximum", n(10.0))]), obj(vec![("maximum", n(5.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(5.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_141() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("maximum", n(10.0))]), obj(vec![("maximum", n(5.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(5.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("maximum", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_142() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("minLength", n(10.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("0123456789")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_143() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("minLength", n(10.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("0123456789")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("minLength", n(10.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_144() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(10.0))]), obj(vec![("maxLength", n(5.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("01234")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_145() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("maxLength", n(10.0))]), obj(vec![("maxLength", n(5.0))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("01234")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("maxLength", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_146() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_147() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_148() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_149() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", s("array"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_150() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("array"), s("null")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_151() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("array")), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("array"), s("null")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", (if rt::truthy(&V::Bool(true)) { call("createMap_createOrdered", &[arr(vec![s("a"), n(1.0)])])? } else { arr(vec![s("a"), n(1.0)]) })), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_152() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string"), s("number")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_153() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string"), s("number")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("string"), s("number")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_154() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_155() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_156() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("boolean"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_157() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("boolean"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_158() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("array")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_159() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", arr(vec![s("array")])), ("allOf", arr(vec![obj(vec![("type", arr(vec![s("string")]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("a")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("array")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_160() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("title", s("Old Title"))]), obj(vec![("title", s("New Title"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("any value")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_161() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("allOf", arr(vec![obj(vec![("title", s("Old Title"))]), obj(vec![("title", s("New Title"))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("any value")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("title", s("New Title"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_162() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("special")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_163() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("special")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("const", s("special"))])])), ("minLength", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_164() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("pattern", s("^s"))])])), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("special")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_165() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("pattern", s("^s"))])])), ("allOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", s("special")), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("anyOf", arr(vec![obj(vec![("pattern", s("^s"))])]))]), obj(vec![("anyOf", arr(vec![obj(vec![("minLength", n(8.0))]), obj(vec![("const", s("special"))])]))])])), ("const", s("special")), ("pattern", s("^s"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_166() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(4.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_167() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(4.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_168() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("maximum", n(5.0))])])), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(4.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_169() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("maximum", n(5.0))])])), ("allOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(4.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("oneOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("maximum", n(5.0))])]))]), obj(vec![("oneOf", arr(vec![obj(vec![("multipleOf", n(2.0))]), obj(vec![("multipleOf", n(3.0))])]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_170() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.25))]), obj(vec![("multipleOf", n(0.5))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(1.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_171() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.25))]), obj(vec![("multipleOf", n(0.5))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(1.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(0.5))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_172() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.02)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.03))]), obj(vec![("multipleOf", n(0.05))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(0.3)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_173() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.02)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.03))]), obj(vec![("multipleOf", n(0.05))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(0.3)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(0.3))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_174() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1191)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.2)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.5))]), obj(vec![("multipleOf", n(0.25))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(2.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_pluginProps.clone(), &s("valid"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// ValidatorPlugin-applied › $# validatorPlugin.handle : $name
/// (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)
#[test]
fn standard_validators__validatorplugin_validatorplugin_applied_line_175() {
    let test = "ValidatorPlugin-applied › $# validatorPlugin.handle : $name (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin-applied.test.ts:1194)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validator: V = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value")?])?;
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("multipleOf", n(0.2)), ("allOf", arr(vec![obj(vec![("multipleOf", n(0.5))]), obj(vec![("multipleOf", n(0.25))])]))])])?;
        let l_pluginProps: V = method_of(&module_value("ValidatorPlugin_validatorPlugin_value")?, "handle", &[obj(vec![("schema", l_schema.clone()), ("storeKeys", port_call("immutable.List", &[arr(vec![])])?), ("value", n(2.0)), ("validate", get_key(&l_validator.clone(), &s("validate"), false)?), ("resource", call("SchemaResource_resourceFromSchema", &[l_schema.clone()])?), ("t", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("onChange", { let l_validator = l_validator.clone(); let l_schema = l_schema.clone(); lambda(move |args: &[V]| -> R { Ok({ return Err(error_new("Error", &[s("Not implemented.")])?); }) }) }), ("internalValue", V::Undef)])], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_pluginProps.clone(), &s("schema"), true)?, "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number")), ("multipleOf", n(1.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,3])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_108() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,3]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(3.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,3])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_109() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,3]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(3.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_1() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_2() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:117)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_117() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:117)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_unique = l_unique.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("duplicates", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("duplicates"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("duplicate-items")), ("keywordLocation", s("/uniqueItems")), ("instanceLocation", s("")), ("context", obj(vec![("duplicates", arr(vec![obj(vec![("value", n(2.0)), ("indexes", arr(vec![n(1.0), n(2.0)]))])]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,1,3,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_3() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,1,3,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(1.0), n(3.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,1,3,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_4() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,1,3,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(1.0), n(3.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [1,2,1,3,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:117)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_5() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, [1,2,1,3,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:117)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0), n(1.0), n(3.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_unique = l_unique.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("duplicates", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("duplicates"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("duplicate-items")), ("keywordLocation", s("/uniqueItems")), ("instanceLocation", s("")), ("context", obj(vec![("duplicates", arr(vec![obj(vec![("value", n(1.0)), ("indexes", arr(vec![n(0.0), n(2.0)]))]), obj(vec![("value", n(2.0)), ("indexes", arr(vec![n(1.0), n(4.0)]))])]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":false}, [2,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_6() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":false}, [2,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(false))])])?, arr(vec![n(2.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":false}, [2,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_7() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":false}, [2,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(false))])])?, arr(vec![n(2.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({}, [2,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_8() {
    let test = "validateUniqueItems › validateUniqueItems({}, [2,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![])])?, arr(vec![n(2.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({}, [2,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_9() {
    let test = "validateUniqueItems › validateUniqueItems({}, [2,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![])])?, arr(vec![n(2.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, {"$port":"immutable.List","args":[[1,2,3]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_10() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, {\"$port\":\"immutable.List\",\"args\":[[1,2,3]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0), n(3.0)])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, {"$port":"immutable.List","args":[[1,2,3]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_11() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, {\"$port\":\"immutable.List\",\"args\":[[1,2,3]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0), n(3.0)])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, {"$port":"immutable.List","args":[[1,2,2]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_12() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, {\"$port\":\"immutable.List\",\"args\":[[1,2,2]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0), n(2.0)])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, {"$port":"immutable.List","args":[[1,2,2]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_13() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, {\"$port\":\"immutable.List\",\"args\":[[1,2,2]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0), n(2.0)])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, {"$port":"immutable.List","args":[[1,2,2]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:117)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_14() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, {\"$port\":\"immutable.List\",\"args\":[[1,2,2]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:117)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0), n(2.0)])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_unique = l_unique.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("duplicates", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("duplicates"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("duplicate-items")), ("keywordLocation", s("/uniqueItems")), ("instanceLocation", s("")), ("context", obj(vec![("duplicates", arr(vec![obj(vec![("value", n(2.0)), ("indexes", arr(vec![n(1.0), n(2.0)]))])]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_15() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(l_unique.clone()) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateUniqueItems › validateUniqueItems({"uniqueItems":true}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_16() {
    let test = "validateUniqueItems › validateUniqueItems({\"uniqueItems\":true}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_unique: V = call("ArrayValidator_validateUniqueItems", &[call("createMap_createOrderedMap", &[obj(vec![("uniqueItems", V::Bool(true))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, [1,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_195() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, [1,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, arr(vec![n(1.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, {"$port":"immutable.List","args":[[1,"a"]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_17() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, {\"$port\":\"immutable.List\",\"args\":[[1,\"a\"]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, port_call("immutable.List", &[arr(vec![n(1.0), s("a")])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2}, [1,2,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_18() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2}, [1,2,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0))])])?, arr(vec![n(1.0), n(2.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"maxContains":2}, [1,2,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_19() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"maxContains\":2}, [1,2,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(2.0))])])?, arr(vec![n(1.0), n(2.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":1,"maxContains":2}, [1,2,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_20() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":1,\"maxContains\":2}, [1,2,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(1.0)), ("maxContains", n(2.0))])])?, arr(vec![n(1.0), n(2.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"boolean"}}, [1,2,true])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_21() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"boolean\"}}, [1,2,true]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("boolean"))]))])])?, arr(vec![n(1.0), n(2.0), V::Bool(true)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":0}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_22() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":0}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(0.0))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2,"maxContains":4}, [1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_23() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2,\"maxContains\":4}, [1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0)), ("maxContains", n(4.0))])])?, arr(vec![n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2,"maxContains":4}, [1,2,3])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_24() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2,\"maxContains\":4}, [1,2,3]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0)), ("maxContains", n(4.0))])])?, arr(vec![n(1.0), n(2.0), n(3.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2,"maxContains":4}, [1,2,3,4])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_25() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2,\"maxContains\":4}, [1,2,3,4]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0)), ("maxContains", n(4.0))])])?, arr(vec![n(1.0), n(2.0), n(3.0), n(4.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"maxContains":2}, [1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_26() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"maxContains\":2}, [1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(2.0))])])?, arr(vec![n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":0,"maxContains":1}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_27() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":0,\"maxContains\":1}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(0.0)), ("maxContains", n(1.0))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, ["a","b"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_28() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, [\"a\",\"b\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), s("b")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, ["a","b"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_202() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, [\"a\",\"b\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), s("b")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("not-found-contains")), ("keywordLocation", s("/contains")), ("context", obj(vec![("minContains", n(1.0)), ("found", n(0.0))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_29() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_30() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("not-found-contains")), ("keywordLocation", s("/contains")), ("context", obj(vec![("minContains", n(1.0)), ("found", n(0.0))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2}, [1,"a","b"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_31() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2}, [1,\"a\",\"b\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0))])])?, arr(vec![n(1.0), s("a"), s("b")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2}, [1,"a","b"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_32() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2}, [1,\"a\",\"b\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0))])])?, arr(vec![n(1.0), s("a"), s("b")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("min-contains")), ("keywordLocation", s("/minContains")), ("context", obj(vec![("minContains", n(2.0)), ("found", n(1.0))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"maxContains":1}, [1,2,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_33() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"maxContains\":1}, [1,2,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(1.0))])])?, arr(vec![n(1.0), n(2.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"maxContains":1}, [1,2,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_34() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"maxContains\":1}, [1,2,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(1.0))])])?, arr(vec![n(1.0), n(2.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("max-contains")), ("keywordLocation", s("/maxContains")), ("context", obj(vec![("maxContains", n(1.0)), ("found", n(2.0))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_35() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_36() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("min-contains")), ("keywordLocation", s("/minContains"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2,"maxContains":4}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_37() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2,\"maxContains\":4}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0)), ("maxContains", n(4.0))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2,"maxContains":4}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_38() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2,\"maxContains\":4}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0)), ("maxContains", n(4.0))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("min-contains")), ("keywordLocation", s("/minContains"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2,"maxContains":4}, [1,2,3,4,5])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_39() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2,\"maxContains\":4}, [1,2,3,4,5]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0)), ("maxContains", n(4.0))])])?, arr(vec![n(1.0), n(2.0), n(3.0), n(4.0), n(5.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"minContains":2,"maxContains":4}, [1,2,3,4,5])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_40() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"minContains\":2,\"maxContains\":4}, [1,2,3,4,5]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("minContains", n(2.0)), ("maxContains", n(4.0))])])?, arr(vec![n(1.0), n(2.0), n(3.0), n(4.0), n(5.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("max-contains")), ("keywordLocation", s("/maxContains"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"maxContains":2}, [1,2,3])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_41() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"maxContains\":2}, [1,2,3]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(2.0))])])?, arr(vec![n(1.0), n(2.0), n(3.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"},"maxContains":2}, [1,2,3])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_42() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"},\"maxContains\":2}, [1,2,3]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))])), ("maxContains", n(2.0))])])?, arr(vec![n(1.0), n(2.0), n(3.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("max-contains")), ("keywordLocation", s("/maxContains"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, {"$port":"immutable.List","args":[[]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_43() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, {\"$port\":\"immutable.List\",\"args\":[[]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, port_call("immutable.List", &[arr(vec![])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{"type":"number"}}, {"$port":"immutable.List","args":[[]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_44() {
    let test = "validateContains › validateContains({\"contains\":{\"type\":\"number\"}}, {\"$port\":\"immutable.List\",\"args\":[[]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:202)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![("type", s("number"))]))])])?, port_call("immutable.List", &[arr(vec![])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("context", (if rt::truthy(&get_key(&l_e.clone(), &s("context"), false)?) { obj(vec![("minContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("minContains"), false)?), ("maxContains", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("maxContains"), false)?), ("found", get_key(&get_key(&l_e.clone(), &s("context"), false)?, &s("found"), false)?)]) } else { V::Undef }))])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("not-found-contains")), ("keywordLocation", s("/contains"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({}, [1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_45() {
    let test = "validateContains › validateContains({}, [1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![])])?, arr(vec![n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":true}, [1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_46() {
    let test = "validateContains › validateContains({\"contains\":true}, [1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", V::Bool(true))])])?, arr(vec![n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateContains › validateContains({"contains":{}}, [1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_47() {
    let test = "validateContains › validateContains({\"contains\":{}}, [1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:195)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateContains", &[call("createMap_createOrderedMap", &[obj(vec![("contains", obj(vec![]))])])?, arr(vec![n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":{"type":"string"}}, ["a","b"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_245() {
    let test = "validateItems › validateItems({\"items\":{\"type\":\"string\"}}, [\"a\",\"b\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, arr(vec![s("a"), s("b")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":{"type":"string"}}, ["a",123])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_48() {
    let test = "validateItems › validateItems({\"items\":{\"type\":\"string\"}}, [\"a\",123]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, arr(vec![s("a"), n(123.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":{"type":"string"}}, ["a",123])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_252() {
    let test = "validateItems › validateItems({\"items\":{\"type\":\"string\"}}, [\"a\",123]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, arr(vec![s("a"), n(123.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":{"type":"string"}}, {"$port":"immutable.List","args":[["a",123]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_49() {
    let test = "validateItems › validateItems({\"items\":{\"type\":\"string\"}}, {\"$port\":\"immutable.List\",\"args\":[[\"a\",123]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, port_call("immutable.List", &[arr(vec![s("a"), n(123.0)])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":{"type":"string"}}, {"$port":"immutable.List","args":[["a",123]]})
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_50() {
    let test = "validateItems › validateItems({\"items\":{\"type\":\"string\"}}, {\"$port\":\"immutable.List\",\"args\":[[\"a\",123]]}) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, port_call("immutable.List", &[arr(vec![s("a"), n(123.0)])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":false}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_51() {
    let test = "validateItems › validateItems({\"items\":false}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", V::Bool(false))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":false}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_52() {
    let test = "validateItems › validateItems({\"items\":false}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", V::Bool(false))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":false}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_53() {
    let test = "validateItems › validateItems({\"items\":false}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", V::Bool(false))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("keywordLocation", s("/items")), ("instanceLocation", s("/0"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"},{"type":"number"}]}, ["a",1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_54() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [\"a\",1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![s("a"), n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"},{"type":"number"}]}, ["a","1"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_55() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [\"a\",\"1\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![s("a"), s("1")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"},{"type":"number"}]}, ["a","1"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_56() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [\"a\",\"1\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![s("a"), s("1")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/1/type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"},{"type":"number"}]}, [1,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_57() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [1,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![n(1.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"},{"type":"number"}]}, [1,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_58() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [1,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![n(1.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/0/type")), ("instanceLocation", s("/0"))]), obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/1/type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"}],"additionalItems":false}, ["a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_59() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"}],\"additionalItems\":false}, [\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"}],"additionalItems":false}, ["a",1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_60() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"}],\"additionalItems\":false}, [\"a\",1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"}],"additionalItems":false}, ["a",1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_61() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"}],\"additionalItems\":false}, [\"a\",1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("keywordLocation", s("/additionalItems")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"}],"additionalItems":{"type":"number"}}, ["a",1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_62() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"}],\"additionalItems\":{\"type\":\"number\"}}, [\"a\",1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"}],"additionalItems":{"type":"number"}}, ["a",1,"2"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_63() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"}],\"additionalItems\":{\"type\":\"number\"}}, [\"a\",1,\"2\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), n(1.0), s("2")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[{"type":"string"}],"additionalItems":{"type":"number"}}, ["a",1,"2"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_64() {
    let test = "validateItems › validateItems({\"items\":[{\"type\":\"string\"}],\"additionalItems\":{\"type\":\"number\"}}, [\"a\",1,\"2\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), n(1.0), s("2")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/type")), ("instanceLocation", s("/2"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[],"additionalItems":false}, [])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_65() {
    let test = "validateItems › validateItems({\"items\":[],\"additionalItems\":false}, []) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![])), ("additionalItems", V::Bool(false))])])?, arr(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[],"additionalItems":false}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_66() {
    let test = "validateItems › validateItems({\"items\":[],\"additionalItems\":false}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![])), ("additionalItems", V::Bool(false))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"items":[],"additionalItems":false}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_67() {
    let test = "validateItems › validateItems({\"items\":[],\"additionalItems\":false}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![])), ("additionalItems", V::Bool(false))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("keywordLocation", s("/additionalItems")), ("instanceLocation", s("/0"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"},{"type":"number"}]}, ["a",1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_68() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [\"a\",1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![s("a"), n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"},{"type":"number"}]}, ["a","1"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_69() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [\"a\",\"1\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![s("a"), s("1")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"},{"type":"number"}]}, ["a","1"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_70() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"},{\"type\":\"number\"}]}, [\"a\",\"1\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?, arr(vec![s("a"), s("1")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/prefixItems/1/type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"}],"items":false}, ["a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_71() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"}],\"items\":false}, [\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?, arr(vec![s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"}],"items":false}, ["a",1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_72() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"}],\"items\":false}, [\"a\",1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"}],"items":false}, ["a",1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_73() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"}],\"items\":false}, [\"a\",1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("keywordLocation", s("/items")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"}],"items":{"type":"number"}}, ["a",1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_74() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"}],\"items\":{\"type\":\"number\"}}, [\"a\",1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"}],"items":{"type":"number"}}, ["a",1,"2"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_75() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"}],\"items\":{\"type\":\"number\"}}, [\"a\",1,\"2\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), n(1.0), s("2")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[{"type":"string"}],"items":{"type":"number"}}, ["a",1,"2"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_76() {
    let test = "validateItems › validateItems({\"prefixItems\":[{\"type\":\"string\"}],\"items\":{\"type\":\"number\"}}, [\"a\",1,\"2\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", obj(vec![("type", s("number"))]))])])?, arr(vec![s("a"), n(1.0), s("2")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/type")), ("instanceLocation", s("/2"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[]}, [1,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_77() {
    let test = "validateItems › validateItems({\"prefixItems\":[]}, [1,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![]))])])?, arr(vec![n(1.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[],"items":{"type":"number"}}, [1,2])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_78() {
    let test = "validateItems › validateItems({\"prefixItems\":[],\"items\":{\"type\":\"number\"}}, [1,2]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![])), ("items", obj(vec![("type", s("number"))]))])])?, arr(vec![n(1.0), n(2.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[],"items":{"type":"number"}}, [1,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_79() {
    let test = "validateItems › validateItems({\"prefixItems\":[],\"items\":{\"type\":\"number\"}}, [1,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![])), ("items", obj(vec![("type", s("number"))]))])])?, arr(vec![n(1.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[],"items":{"type":"number"}}, [1,"a"])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_80() {
    let test = "validateItems › validateItems({\"prefixItems\":[],\"items\":{\"type\":\"number\"}}, [1,\"a\"]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![])), ("items", obj(vec![("type", s("number"))]))])])?, arr(vec![n(1.0), s("a")]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[],"items":false}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_81() {
    let test = "validateItems › validateItems({\"prefixItems\":[],\"items\":false}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:245)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![])), ("items", V::Bool(false))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateItems › validateItems({"prefixItems":[],"items":false}, [1])
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_82() {
    let test = "validateItems › validateItems({\"prefixItems\":[],\"items\":false}, [1]) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:252)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ArrayValidator_validateItems", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![])), ("items", V::Bool(false))])])?, arr(vec![n(1.0)]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), obj(vec![("recursive", V::Bool(true))])])?])?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", get_key(&l_e.clone(), &s("instanceLocation"), false)?)])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("keywordLocation", s("/items")), ("instanceLocation", s("/0"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, 1, recursive: 0)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_310() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, 1, recursive: 0) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(false))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, arr(vec![s("1")]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, 1,2, recursive: 0)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_83() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, 1,2, recursive: 0) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(false))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, arr(vec![n(1.0), n(2.0)]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, 1,2, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_84() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, 1,2, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, arr(vec![n(1.0), s("2")]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, 1,2, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_317() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, 1,2, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, arr(vec![n(1.0), s("2")]), l_finalParams.clone()], false)?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_finalParams = l_finalParams.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", { let t = get_key(&l_e.clone(), &s("instanceLocation"), false)?; if rt::truthy(&t) { t } else { s("") } })])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("keywordLocation", s("/items/type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":[{"type":"string"}],"additionalItems":false}, a,1, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_85() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":[{\"type\":\"string\"}],\"additionalItems\":false}, a,1, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":[{"type":"string"}],"additionalItems":false}, a,1, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_86() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":[{\"type\":\"string\"}],\"additionalItems\":false}, a,1, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), l_finalParams.clone()], false)?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_finalParams = l_finalParams.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", { let t = get_key(&l_e.clone(), &s("instanceLocation"), false)?; if rt::truthy(&t) { t } else { s("") } })])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("keywordLocation", s("/additionalItems")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"prefixItems":[{"type":"string"}],"items":false}, a,1, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_87() {
    let test = "arrayValidator › arrayValidator.validate({\"prefixItems\":[{\"type\":\"string\"}],\"items\":false}, a,1, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"prefixItems":[{"type":"string"}],"items":false}, a,1, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_88() {
    let test = "arrayValidator › arrayValidator.validate({\"prefixItems\":[{\"type\":\"string\"}],\"items\":false}, a,1, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?, arr(vec![s("a"), n(1.0)]), l_finalParams.clone()], false)?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_finalParams = l_finalParams.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", { let t = get_key(&l_e.clone(), &s("instanceLocation"), false)?; if rt::truthy(&t) { t } else { s("") } })])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("keywordLocation", s("/items")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, null, recursive: 0)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_89() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, null, recursive: 0) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, V::Null, l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, undefined, recursive: 0)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_90() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, undefined, recursive: 0) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, V::Undef, l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"string"}}, [object Object], recursive: 0)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_91() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"string\"}}, [object Object], recursive: 0) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, obj(vec![]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, [object Object], recursive: 2)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_92() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, [object Object], recursive: 2) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, port_call("immutable.List", &[arr(vec![s("1"), s("2"), n(3.0)])])?, l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":{"type":"number"}}, [object Object], recursive: 2)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_93() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":{\"type\":\"number\"}}, [object Object], recursive: 2) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, port_call("immutable.List", &[arr(vec![s("1"), s("2"), n(3.0)])])?, l_finalParams.clone()], false)?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_finalParams = l_finalParams.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", { let t = get_key(&l_e.clone(), &s("instanceLocation"), false)?; if rt::truthy(&t) { t } else { s("") } })])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("instanceLocation", s("/0"))]), obj(vec![("error", s("wrong-type")), ("instanceLocation", s("/1"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":[{"type":"number"},{"type":"number"},{"type":"number"}],"additionalItems":false}, no-tuple,3,no-tuple, recursive: 2)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_94() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":[{\"type\":\"number\"},{\"type\":\"number\"},{\"type\":\"number\"}],\"additionalItems\":false}, no-tuple,3,no-tuple, recursive: 2) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![s("no-tuple"), n(3.0), s("no-tuple")]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":[{"type":"number"},{"type":"number"},{"type":"number"}],"additionalItems":false}, no-tuple,3,no-tuple, recursive: 2)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_95() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":[{\"type\":\"number\"},{\"type\":\"number\"},{\"type\":\"number\"}],\"additionalItems\":false}, no-tuple,3,no-tuple, recursive: 2) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![s("no-tuple"), n(3.0), s("no-tuple")]), l_finalParams.clone()], false)?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_finalParams = l_finalParams.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", { let t = get_key(&l_e.clone(), &s("instanceLocation"), false)?; if rt::truthy(&t) { t } else { s("") } })])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("wrong-type")), ("instanceLocation", s("/0"))]), obj(vec![("error", s("wrong-type")), ("instanceLocation", s("/2"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":[{"type":"number"},{"type":"number"},{"type":"number"}],"additionalItems":false}, 1,2,3,4, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_96() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":[{\"type\":\"number\"},{\"type\":\"number\"},{\"type\":\"number\"}],\"additionalItems\":false}, 1,2,3,4, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![n(1.0), n(2.0), n(3.0), n(4.0)]), l_finalParams.clone()], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// arrayValidator › arrayValidator.validate({"items":[{"type":"number"},{"type":"number"},{"type":"number"}],"additionalItems":false}, 1,2,3,4, recursive: 1)
/// (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)
#[test]
fn new_mock_state__validators_arrayvalidator_arrayvalidator_line_97() {
    let test = "arrayValidator › arrayValidator.validate({\"items\":[{\"type\":\"number\"},{\"type\":\"number\"},{\"type\":\"number\"}],\"additionalItems\":false}, 1,2,3,4, recursive: 1) (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.test.ts:317)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_finalParams: V = op("{...}", &[call("Validator_makeParams", &[])?, obj(vec![("recursive", V::Bool(true))]), l_state.clone()])?;
        let _ = method_of(&module_value("ArrayValidator_arrayItemsValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("items", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))]), obj(vec![("type", s("number"))])])), ("additionalItems", V::Bool(false))])])?, arr(vec![n(1.0), n(2.0), n(3.0), n(4.0)]), l_finalParams.clone()], false)?;
        let l_simplifiedErrors: V = method_of(&get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?, "map", &[{ let l_state = l_state.clone(); let l_finalParams = l_finalParams.clone(); lambda(move |args: &[V]| -> R { let l_e: V = arg(args, 0); Ok(obj(vec![("error", get_key(&l_e.clone(), &s("error"), false)?), ("keywordLocation", get_key(&l_e.clone(), &s("keywordLocation"), false)?), ("instanceLocation", { let t = get_key(&l_e.clone(), &s("instanceLocation"), false)?; if rt::truthy(&t) { t } else { s("") } })])) }) }], false)?;
        let got: R = (|| -> R { Ok(l_simplifiedErrors.clone()) })();
        expect("toMatchObject", got, Some(arr(vec![obj(vec![("error", s("additional-items")), ("instanceLocation", s("/3"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo@example.org): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_56() {
    let test = "validateEmail › validateEmail(demo@example.org): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo@example.org.de.tld): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_1() {
    let test = "validateEmail › validateEmail(demo@example.org.de.tld): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo@example.org.de.tld")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo.some@example.org.de.tld): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_2() {
    let test = "validateEmail › validateEmail(demo.some@example.org.de.tld): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo.some@example.org.de.tld")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo.some292@example.org.de.tld): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_3() {
    let test = "validateEmail › validateEmail(demo.some292@example.org.de.tld): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo.some292@example.org.de.tld")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(92demo.some_234-23@example.org): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_4() {
    let test = "validateEmail › validateEmail(92demo.some_234-23@example.org): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("92demo.some_234-23@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(92demo.some_234-23@example.o): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_5() {
    let test = "validateEmail › validateEmail(92demo.some_234-23@example.o): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("92demo.some_234-23@example.o")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo@example): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_6() {
    let test = "validateEmail › validateEmail(demo@example): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo@example")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo.de@example): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_7() {
    let test = "validateEmail › validateEmail(demo.de@example): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo.de@example")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo@example,org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_8() {
    let test = "validateEmail › validateEmail(demo@example,org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo@example,org")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo,dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_9() {
    let test = "validateEmail › validateEmail(demo,dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo,dee@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo@,dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_10() {
    let test = "validateEmail › validateEmail(demo@,dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo@,dee@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo@dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_11() {
    let test = "validateEmail › validateEmail(demo@dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo@dee@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo..dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_12() {
    let test = "validateEmail › validateEmail(demo..dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo..dee@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo(dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_13() {
    let test = "validateEmail › validateEmail(demo(dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo(dee@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEmail › validateEmail(demo)dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_14() {
    let test = "validateEmail › validateEmail(demo)dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("EmailValidator_validateEmail", &[s("demo)dee@example.org")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxString({"minLength":2}, "te")
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_300() {
    let test = "validateMinMax › validateMinMaxString({\"minLength\":2}, \"te\") (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minLength", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorString_validateMinMaxString", &[l_orderedSchema.clone(), s("te"), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxString({"minLength":2}, "t")
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_1() {
    let test = "validateMinMax › validateMinMaxString({\"minLength\":2}, \"t\") (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minLength", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorString_validateMinMaxString", &[l_orderedSchema.clone(), s("t"), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxString({"minLength":1}, "")
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_2() {
    let test = "validateMinMax › validateMinMaxString({\"minLength\":1}, \"\") (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minLength", n(1.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorString_validateMinMaxString", &[l_orderedSchema.clone(), s(""), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxString({"maxLength":2}, "te")
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_3() {
    let test = "validateMinMax › validateMinMaxString({\"maxLength\":2}, \"te\") (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maxLength", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorString_validateMinMaxString", &[l_orderedSchema.clone(), s("te"), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxString({"maxLength":2}, "tex")
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_4() {
    let test = "validateMinMax › validateMinMaxString({\"maxLength\":2}, \"tex\") (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maxLength", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorString_validateMinMaxString", &[l_orderedSchema.clone(), s("tex"), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxString({"maxLength":2}, "te")
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_5() {
    let test = "validateMinMax › validateMinMaxString({\"maxLength\":2}, \"te\") (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:300)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maxLength", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorString_validateMinMaxString", &[l_orderedSchema.clone(), s("te"), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"minimum":2}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_310() {
    let test = "validateMinMax › validateMinMaxNumber({\"minimum\":2}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"minimum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_6() {
    let test = "validateMinMax › validateMinMaxNumber({\"minimum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"maximum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_7() {
    let test = "validateMinMax › validateMinMaxNumber({\"maximum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"maximum":2}, 3)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_8() {
    let test = "validateMinMax › validateMinMaxNumber({\"maximum\":2}, 3) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(3.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_9() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":2}, 3)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_10() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":2}, 3) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(3.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":2}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_11() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":2}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_12() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"minimum":2}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_13() {
    let test = "validateMinMax › validateMinMaxNumber({\"minimum\":2}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"minimum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_14() {
    let test = "validateMinMax › validateMinMaxNumber({\"minimum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"maximum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_15() {
    let test = "validateMinMax › validateMinMaxNumber({\"maximum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"maximum":2}, 3)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_16() {
    let test = "validateMinMax › validateMinMaxNumber({\"maximum\":2}, 3) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(3.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_17() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":2}, 3)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_18() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":2}, 3) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(3.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":2}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_19() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":2}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_20() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"minimum":2,"exclusiveMinimum":1}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_21() {
    let test = "validateMinMax › validateMinMaxNumber({\"minimum\":2,\"exclusiveMinimum\":1}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minimum", n(2.0)), ("exclusiveMinimum", n(1.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"minimum":2,"exclusiveMinimum":1}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_22() {
    let test = "validateMinMax › validateMinMaxNumber({\"minimum\":2,\"exclusiveMinimum\":1}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minimum", n(2.0)), ("exclusiveMinimum", n(1.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"maximum":1,"exclusiveMaximum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_23() {
    let test = "validateMinMax › validateMinMaxNumber({\"maximum\":1,\"exclusiveMaximum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maximum", n(1.0)), ("exclusiveMaximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"maximum":1,"exclusiveMaximum":2}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_24() {
    let test = "validateMinMax › validateMinMaxNumber({\"maximum\":1,\"exclusiveMaximum\":2}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maximum", n(1.0)), ("exclusiveMaximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":true,"minimum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_25() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":true,\"minimum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", V::Bool(true)), ("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":true,"minimum":2}, 3)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_26() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":true,\"minimum\":2}, 3) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", V::Bool(true)), ("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(3.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":false,"minimum":2}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_27() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":false,\"minimum\":2}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", V::Bool(false)), ("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMinimum":false,"minimum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_28() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMinimum\":false,\"minimum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMinimum", V::Bool(false)), ("minimum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":true,"maximum":2}, 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_29() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":true,\"maximum\":2}, 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", V::Bool(true)), ("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(1.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":true,"maximum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_30() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":true,\"maximum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", V::Bool(true)), ("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":false,"maximum":2}, 3)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_31() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":false,\"maximum\":2}, 3) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", V::Bool(false)), ("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(3.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"exclusiveMaximum":false,"maximum":2}, 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_32() {
    let test = "validateMinMax › validateMinMaxNumber({\"exclusiveMaximum\":false,\"maximum\":2}, 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("exclusiveMaximum", V::Bool(false)), ("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), n(2.0), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxNumber({"maximum":2}, undefined)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_33() {
    let test = "validateMinMax › validateMinMaxNumber({\"maximum\":2}, undefined) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:310)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maximum", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorNumber_validateMinMaxNumber", &[l_orderedSchema.clone(), V::Undef, l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"minItems":2}, ["text1"])
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_320() {
    let test = "validateMinMax › validateMinMaxArray({\"minItems\":2}, [\"text1\"]) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), arr(vec![s("text1")]), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"minItems":2}, ["text1","text2"])
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_34() {
    let test = "validateMinMax › validateMinMaxArray({\"minItems\":2}, [\"text1\",\"text2\"]) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), arr(vec![s("text1"), s("text2")]), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"maxItems":2}, ["text1","text2"])
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_35() {
    let test = "validateMinMax › validateMinMaxArray({\"maxItems\":2}, [\"text1\",\"text2\"]) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maxItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), arr(vec![s("text1"), s("text2")]), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"maxItems":2}, ["text1","text2","text3"])
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_36() {
    let test = "validateMinMax › validateMinMaxArray({\"maxItems\":2}, [\"text1\",\"text2\",\"text3\"]) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maxItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), arr(vec![s("text1"), s("text2"), s("text3")]), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"minItems":2}, {"$port":"immutable.List","args":[["text1"]]})
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_37() {
    let test = "validateMinMax › validateMinMaxArray({\"minItems\":2}, {\"$port\":\"immutable.List\",\"args\":[[\"text1\"]]}) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), port_call("immutable.List", &[arr(vec![s("text1")])])?, l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"minItems":2}, {"$port":"immutable.List","args":[["text1","text2"]]})
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_38() {
    let test = "validateMinMax › validateMinMaxArray({\"minItems\":2}, {\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("minItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"maxItems":2}, {"$port":"immutable.List","args":[["text1","text2"]]})
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_39() {
    let test = "validateMinMax › validateMinMaxArray({\"maxItems\":2}, {\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maxItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxArray({"maxItems":2}, {"$port":"immutable.List","args":[["text1","text2","text3"]]})
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_40() {
    let test = "validateMinMax › validateMinMaxArray({\"maxItems\":2}, {\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\",\"text3\"]]}) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:320)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("maxItems", n(2.0))])])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorArray_validateMinMaxArray", &[l_orderedSchema.clone(), port_call("immutable.List", &[arr(vec![s("text1"), s("text2"), s("text3")])])?, l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 0)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_330() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 0) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 1)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_41() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 1) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 2)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_42() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 2) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 3)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_43() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 3) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 4)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_44() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 4) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 5)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_45() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 5) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 6)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_46() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 6) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMinMax › validateMinMaxObject(undefined, undefined) (row 7)
/// (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)
#[test]
fn create_map__validators_minmaxvalidator_minmaxvalidator_line_47() {
    let test = "validateMinMax › validateMinMaxObject(undefined, undefined) (row 7) (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidator.test.ts:330)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_validateMinMaxTestObject: V = arr(vec![arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2"))]), n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))]), n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1"))])])?, n(1.0)]), arr(vec![obj(vec![("minProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2"))])])?, n(0.0)]), arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)])]);
        let l__36_row: V = arr(vec![obj(vec![("maxProperties", n(2.0))]), call("createMap_createMap", &[obj(vec![("a", s("text1")), ("b", s("text2")), ("c", s("text3"))])])?, n(1.0)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[l_schema.clone()])?;
        let l_output: V = class_new("ValidatorOutput_ValidatorOutput", &[])?;
        let _ = call("MinMaxValidatorObject_validateMinMaxObject", &[l_orderedSchema.clone(), l_value.clone(), l_output.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_output.clone(), &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2}, 2) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_275() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2}, 2) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(2.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2}, 3) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_1() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2}, 3) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(3.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2}, 4) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_2() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2}, 4) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(4.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2}, -4) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_3() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2}, -4) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(-4.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2}, 0) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_4() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2}, 0) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":15}, 30) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_5() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":15}, 30) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(15.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(30.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":150}, 300) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_6() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":150}, 300) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(150.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(300.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":15000}, 300000) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_7() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":15000}, 300000) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(15000.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(300000.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":15000000000}, 300000000000) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_8() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":15000000000}, 300000000000) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(15000000000.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(300000000000.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2}, undefined) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_9() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2}, undefined) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number"}, undefined) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_10() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\"}, undefined) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number"))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"integer","multipleOf":2.1}, 2.1) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_11() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"integer\",\"multipleOf\":2.1}, 2.1) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("integer")), ("multipleOf", n(2.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(2.1)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2.1}, 2.2) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_12() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2.1}, 2.2) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(2.2)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":2.1}, 4.2) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_13() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":2.1}, 4.2) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(2.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(4.2)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":3}, 6) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_14() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":3}, 6) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(3.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(6.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":3}, 9) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_15() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":3}, 9) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(3.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(9.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":3}, 9.0001) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_16() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":3}, 9.0001) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(3.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(9.0001)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":3}, 90000) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_17() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":3}, 90000) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(3.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(90000.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":3}, 10.1) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_18() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":3}, 10.1) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(3.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(10.1)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.1) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_19() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.1) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.1)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.2) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_20() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.2) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.2)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.3) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_21() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.3) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.3)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.4) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_22() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.4) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.4)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.5) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_23() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.5) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.5)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.6) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_24() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.6) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.6)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.7) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_25() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.7) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.7)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.8) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_26() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.8) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.8)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.1}, 0.9) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_27() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.1}, 0.9) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.1))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.9)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 1) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_28() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 1) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(1.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.01) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_29() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.01) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.01)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.02) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_30() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.02) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.02)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.03) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_31() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.03) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.03)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.04) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_32() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.04) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.04)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.05) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_33() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.05) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.05)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.06) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_34() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.06) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.06)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.07) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_35() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.07) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.07)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.08) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_36() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.08) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.08)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.09) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_37() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.09) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.09)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.1) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_38() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.1) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.1)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.11) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_39() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.11) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.11)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.12) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_40() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.12) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.12)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.025) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_41() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.025) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.025)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 0.123) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_42() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 0.123) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.123)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.0001}, 1033330.13) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_43() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.0001}, 1033330.13) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.0001))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(1033330.13)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":1e-7}, 1033330.1234654) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_44() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":1e-7}, 1033330.1234654) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(1e-7))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(1033330.1234654)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":1e-9}, 1033330.123465445) : true
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_45() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":1e-9}, 1033330.123465445) : true (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(1e-9))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(1033330.123465445)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":1e-7}, 1033330.00000015) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_46() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":1e-7}, 1033330.00000015) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(1e-7))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(1033330.00000015)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0.01}, 1033330.0001) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_47() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0.01}, 1033330.0001) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.01))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(1033330.0001)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0}, 0) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_48() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0}, 0) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateMultipleOf › validateMultipleOf({"type":"number","multipleOf":0}, 1) : false
/// (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)
#[test]
fn create_ordered_map__validators_multipleofvalidator_multipleofvalidator_line_49() {
    let test = "validateMultipleOf › validateMultipleOf({\"type\":\"number\",\"multipleOf\":0}, 1) : false (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.test.ts:275)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_orderedSchema: V = call("createMap_createOrderedMap", &[obj(vec![("type", s("number")), ("multipleOf", n(0.0))])])?;
        let got: R = (|| -> R { Ok(call("MultipleOfValidator_validateMultipleOf", &[method_of(&l_orderedSchema.clone(), "get", &[s("multipleOf")], false)?, n(1.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 0)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_184() {
    let test = "validateObject › validateObject(undefined, undefined) (row 0) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object"))]), obj(vec![]), n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 1)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_1() {
    let test = "validateObject › validateObject(undefined, undefined) (row 1) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("name", s("demo"))]), n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 2)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_2() {
    let test = "validateObject › validateObject(undefined, undefined) (row 2) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), obj(vec![("name", s("demo"))]), n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 3)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_3() {
    let test = "validateObject › validateObject(undefined, undefined) (row 3) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), obj(vec![("name", s("demo")), ("street", s("long-street"))]), n(1.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 4)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn create_map__validators_objectvalidator_objectvalidator_line_184() {
    let test = "validateObject › validateObject(undefined, undefined) (row 4) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), call("createMap_createMap", &[obj(vec![("name", s("demo"))])])?, n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 5)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn create_map__validators_objectvalidator_objectvalidator_line_1() {
    let test = "validateObject › validateObject(undefined, undefined) (row 5) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), call("createMap_createMap", &[obj(vec![("name", s("demo")), ("street", s("long-street"))])])?, n(1.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 6)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn create_map__validators_objectvalidator_objectvalidator_line_2() {
    let test = "validateObject › validateObject(undefined, undefined) (row 6) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))]), call("createMap_createMap", &[obj(vec![("name", s("abc"))])])?, n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 7)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn create_map__validators_objectvalidator_objectvalidator_line_3() {
    let test = "validateObject › validateObject(undefined, undefined) (row 7) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), call("createMap_createMap", &[obj(vec![("name", s("demo"))])])?, n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 8)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn create_map__validators_objectvalidator_objectvalidator_line_4() {
    let test = "validateObject › validateObject(undefined, undefined) (row 8) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), call("createMap_createMap", &[obj(vec![("name", s("demo"))])])?, n(1.0), obj(vec![("recursive", V::Bool(true))])]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 9)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_4() {
    let test = "validateObject › validateObject(undefined, undefined) (row 9) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), obj(vec![("name", s("demo"))]), n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 10)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_5() {
    let test = "validateObject › validateObject(undefined, undefined) (row 10) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))]), obj(vec![("name", s("demo"))]), n(1.0), obj(vec![("recursive", V::Bool(true))])]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 11)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_6() {
    let test = "validateObject › validateObject(undefined, undefined) (row 11) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("properties", obj(vec![("name", V::Null)]))]), obj(vec![("name", s("demo"))]), n(0.0), obj(vec![("recursive", V::Bool(true))])]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 12)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_7() {
    let test = "validateObject › validateObject(undefined, undefined) (row 12) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))]), obj(vec![("name", s("abc"))]), n(0.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateObject › validateObject(undefined, undefined) (row 13)
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_8() {
    let test = "validateObject › validateObject(undefined, undefined) (row 13) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:184)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))]), obj(vec![("name_user", s("abc"))]), n(1.0), V::Undef]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_value: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let l_options: V = get_key(&l__36_row.clone(), &n(3.0), false)?;
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = call("ObjectValidator_validateObject", &[call("createMap_createOrderedMap", &[l_schema.clone()])?, l_value.clone(), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone(), l_options.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object"}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_257() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\"}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?, obj(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object"}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_258() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\"}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?, obj(vec![]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_9() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, obj(vec![("name", s("demo"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_10() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, obj(vec![("name", s("demo"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_11() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, obj(vec![("name", s("demo")), ("street", s("long-street"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_12() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, obj(vec![("name", s("demo")), ("street", s("long-street"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("error", s("additional-properties")), ("instanceLocation", s("")), ("keywordLocation", s("/additionalProperties"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_13() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, obj(vec![("name", s("demo"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_14() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, obj(vec![("name", s("demo"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_15() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:257)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, obj(vec![("name_user", s("demo"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object])
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_16() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:258)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, obj(vec![("name_user", s("demo"))]), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("error", s("pattern-not-matching")), ("context", obj(vec![("pattern", s("^((?!user).)*$")), ("patternError", V::Undef)])), ("instanceLocation", s("")), ("keywordLocation", s("/propertyNames/pattern"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object"}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_271() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\"}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?, call("createMap_createOrderedMap", &[obj(vec![])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object"}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_272() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\"}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?, call("createMap_createOrderedMap", &[obj(vec![])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_17() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name", s("demo"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_18() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name", s("demo"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_19() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name", s("demo")), ("street", s("long-street"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","additionalProperties":false,"properties":{"name":{"type":"number"}}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_20() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"name\":{\"type\":\"number\"}}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("additionalProperties", V::Bool(false)), ("properties", obj(vec![("name", obj(vec![("type", s("number"))]))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name", s("demo")), ("street", s("long-street"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("error", s("additional-properties")), ("instanceLocation", s("")), ("keywordLocation", s("/additionalProperties"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_21() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name", s("demo"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_22() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name", s("demo"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_23() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:271)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name_user", s("demo"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errCount"), false)?, n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// objectValidator › objectValidator.validate({"type":"object","propertyNames":{"pattern":"^((?!user).)*$"}}, [object Object]) - as immutable
/// (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)
#[test]
fn new_mock_state__validators_objectvalidator_objectvalidator_line_24() {
    let test = "objectValidator › objectValidator.validate({\"type\":\"object\",\"propertyNames\":{\"pattern\":\"^((?!user).)*$\"}}, [object Object]) - as immutable (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.test.ts:272)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let _ = method_of(&module_value("ObjectValidator_objectValidator_value")?, "validate", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^((?!user).)*$"))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("name_user", s("demo"))])])?, op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?], false)?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("error", s("pattern-not-matching")), ("context", obj(vec![("pattern", s("^((?!user).)*$")), ("patternError", V::Undef)])), ("instanceLocation", s("")), ("keywordLocation", s("/propertyNames/pattern"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string"}]}, "1")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_93() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\"}]}, \"1\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, s("1"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string"}]}, "1")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_97() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\"}]}, \"1\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, s("1"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"}]}, "1")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_1() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"}]}, \"1\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))])]))])])?, "get", &[s("oneOf")], false)?, s("1"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"}]}, "1")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:95)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_95() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"}]}, \"1\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:95)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))])]))])])?, "get", &[s("oneOf")], false)?, s("1"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("context", obj(vec![("actual", s("string"))])), ("error", s("wrong-type")), ("instanceLocation", s("")), ("keywordLocation", s("/oneOf/type"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"}]}, 1)
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_2() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"}]}, 1) (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))])]))])])?, "get", &[s("oneOf")], false)?, n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"}]}, 1)
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_3() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"}]}, 1) (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))])]))])])?, "get", &[s("oneOf")], false)?, n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string"}]}, 1)
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_4() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\"}]}, 1) (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string"}]}, 1)
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:95)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_5() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\"}]}, 1) (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:95)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("context", obj(vec![("actual", s("number"))])), ("error", s("wrong-type")), ("instanceLocation", s("")), ("keywordLocation", s("/oneOf/type"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"},{"type":"string"}]}, 1)
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_6() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"},{\"type\":\"string\"}]}, 1) (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"},{"type":"string"}]}, 1)
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_7() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"},{\"type\":\"string\"}]}, 1) (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, n(1.0), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"},{"type":"string"}]}, "1")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_8() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"},{\"type\":\"string\"}]}, \"1\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, s("1"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"number"},{"type":"string"}]}, "1")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_9() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"number\"},{\"type\":\"string\"}]}, \"1\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("number"))]), obj(vec![("type", s("string"))])]))])])?, "get", &[s("oneOf")], false)?, s("1"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string","oneOf":[{"type":"string","const":"valid-a"},{"type":"string","const":"valid-b"}]}]}, "valid-a")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_10() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\",\"oneOf\":[{\"type\":\"string\",\"const\":\"valid-a\"},{\"type\":\"string\",\"const\":\"valid-b\"}]}]}, \"valid-a\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("type", s("string")), ("const", s("valid-a"))]), obj(vec![("type", s("string")), ("const", s("valid-b"))])]))])]))])])?, "get", &[s("oneOf")], false)?, s("valid-a"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string","oneOf":[{"type":"string","const":"valid-a"},{"type":"string","const":"valid-b"}]}]}, "valid-a")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_11() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\",\"oneOf\":[{\"type\":\"string\",\"const\":\"valid-a\"},{\"type\":\"string\",\"const\":\"valid-b\"}]}]}, \"valid-a\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("type", s("string")), ("const", s("valid-a"))]), obj(vec![("type", s("string")), ("const", s("valid-b"))])]))])]))])])?, "get", &[s("oneOf")], false)?, s("valid-a"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string","oneOf":[{"type":"string","const":"valid-a"},{"type":"string","const":"valid-b"}]}]}, "valid-b")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_12() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\",\"oneOf\":[{\"type\":\"string\",\"const\":\"valid-a\"},{\"type\":\"string\",\"const\":\"valid-b\"}]}]}, \"valid-b\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("type", s("string")), ("const", s("valid-a"))]), obj(vec![("type", s("string")), ("const", s("valid-b"))])]))])]))])])?, "get", &[s("oneOf")], false)?, s("valid-b"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string","oneOf":[{"type":"string","const":"valid-a"},{"type":"string","const":"valid-b"}]}]}, "valid-b")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_13() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\",\"oneOf\":[{\"type\":\"string\",\"const\":\"valid-a\"},{\"type\":\"string\",\"const\":\"valid-b\"}]}]}, \"valid-b\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:97)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("type", s("string")), ("const", s("valid-a"))]), obj(vec![("type", s("string")), ("const", s("valid-b"))])]))])]))])])?, "get", &[s("oneOf")], false)?, s("valid-b"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string","oneOf":[{"type":"string","const":"valid-a"},{"type":"string","const":"valid-b"}]}]}, "invalid")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_14() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\",\"oneOf\":[{\"type\":\"string\",\"const\":\"valid-a\"},{\"type\":\"string\",\"const\":\"valid-b\"}]}]}, \"invalid\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:93)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("type", s("string")), ("const", s("valid-a"))]), obj(vec![("type", s("string")), ("const", s("valid-b"))])]))])]))])])?, "get", &[s("oneOf")], false)?, s("invalid"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&l_r.clone(), &s("errorCount"), false)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateOneOf › oneOfValidator({"oneOf":[{"type":"string","oneOf":[{"type":"string","const":"valid-a"},{"type":"string","const":"valid-b"}]}]}, "invalid")
/// (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:95)
#[test]
fn new_mock_state__validators_oneofvalidator_oneofvalidator_line_15() {
    let test = "validateOneOf › oneOfValidator({\"oneOf\":[{\"type\":\"string\",\"oneOf\":[{\"type\":\"string\",\"const\":\"valid-a\"},{\"type\":\"string\",\"const\":\"valid-b\"}]}]}, \"invalid\") (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.test.ts:95)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_state: V = call("ValidatorState_mock_newMockState", &[])?;
        let l_r: V = call("OneOfValidator_validateOneOf", &[method_of(&call("createMap_createOrderedMap", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("type", s("string")), ("const", s("valid-a"))]), obj(vec![("type", s("string")), ("const", s("valid-b"))])]))])]))])])?, "get", &[s("oneOf")], false)?, s("invalid"), op("{...}", &[call("Validator_makeParams", &[])?, l_state.clone()])?])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_state.clone(), &s("output"), false)?, &s("errors"), false)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("error", s("const-mismatch")), ("context", obj(vec![("const", s("valid-a"))])), ("instanceLocation", s("")), ("keywordLocation", s("/oneOf/oneOf/const"))]), obj(vec![("error", s("const-mismatch")), ("context", obj(vec![("const", s("valid-b"))])), ("instanceLocation", s("")), ("keywordLocation", s("/oneOf/oneOf/const"))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern("blabla", "^[bla]*$", true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_16() {
    let test = "validatePattern › validatePattern(\"blabla\", \"^[bla]*$\", true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[s("blabla"), s("^[bla]*$")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern("wawawa", "^[bla]*$", false): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_1() {
    let test = "validatePattern › validatePattern(\"wawawa\", \"^[bla]*$\", false): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[s("wawawa"), s("^[bla]*$")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern("wawawa", undefined, true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_2() {
    let test = "validatePattern › validatePattern(\"wawawa\", undefined, true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[s("wawawa"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern("wawawa", undefined, true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_3() {
    let test = "validatePattern › validatePattern(\"wawawa\", undefined, true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[s("wawawa"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern("wawawa", "^[bla]*$", false): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_4() {
    let test = "validatePattern › validatePattern(\"wawawa\", \"^[bla]*$\", false): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[s("wawawa"), s("^[bla]*$")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern("wawawa", "^[bla]*$", false): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_5() {
    let test = "validatePattern › validatePattern(\"wawawa\", \"^[bla]*$\", false): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[s("wawawa"), s("^[bla]*$")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern(122, "^[bla]*$", true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_6() {
    let test = "validatePattern › validatePattern(122, \"^[bla]*$\", true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[n(122.0), s("^[bla]*$")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern([], "^[bla]*$", true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_7() {
    let test = "validatePattern › validatePattern([], \"^[bla]*$\", true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[arr(vec![]), s("^[bla]*$")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validatePattern › validatePattern([], undefined, true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_8() {
    let test = "validatePattern › validatePattern([], undefined, true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("PatternValidator_validatePattern", &[arr(vec![]), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("text1", string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_29() {
    let test = "checkValueExists › checkValueExists(\"text1\", string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("string"), s("text1")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("", string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_1() {
    let test = "checkValueExists › checkValueExists(\"\", string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("string"), s("")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(undefined, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_2() {
    let test = "checkValueExists › checkValueExists(undefined, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(0, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_3() {
    let test = "checkValueExists › checkValueExists(0, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("string"), n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(true, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_4() {
    let test = "checkValueExists › checkValueExists(true, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("string"), V::Bool(true)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists([], string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_5() {
    let test = "checkValueExists › checkValueExists([], string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("string"), arr(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists({}, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_6() {
    let test = "checkValueExists › checkValueExists({}, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("string"), obj(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(0, number)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_7() {
    let test = "checkValueExists › checkValueExists(0, number) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("number"), n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("", number)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_8() {
    let test = "checkValueExists › checkValueExists(\"\", number) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("number"), s("")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("", number)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_9() {
    let test = "checkValueExists › checkValueExists(\"\", number) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("number"), s("")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(0, integer)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_10() {
    let test = "checkValueExists › checkValueExists(0, integer) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("integer"), n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("", integer)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_11() {
    let test = "checkValueExists › checkValueExists(\"\", integer) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("integer"), s("")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("", integer)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_12() {
    let test = "checkValueExists › checkValueExists(\"\", integer) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("integer"), s("")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(true, boolean)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_13() {
    let test = "checkValueExists › checkValueExists(true, boolean) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("boolean"), V::Bool(true)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(false, boolean)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_14() {
    let test = "checkValueExists › checkValueExists(false, boolean) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("boolean"), V::Bool(false)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(undefined, boolean)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_15() {
    let test = "checkValueExists › checkValueExists(undefined, boolean) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("boolean"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists([], array)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_16() {
    let test = "checkValueExists › checkValueExists([], array) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("array"), arr(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("", array)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_17() {
    let test = "checkValueExists › checkValueExists(\"\", array) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("array"), s("")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(undefined, array)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_18() {
    let test = "checkValueExists › checkValueExists(undefined, array) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("array"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists({}, object)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_19() {
    let test = "checkValueExists › checkValueExists({}, object) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("object"), obj(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists("", object)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_20() {
    let test = "checkValueExists › checkValueExists(\"\", object) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("object"), s("")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkValueExists › checkValueExists(undefined, object)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_21() {
    let test = "checkValueExists › checkValueExists(undefined, object) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("RequiredValidator_checkValueExists", &[s("object"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("text1", stringiiii): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_46() {
    let test = "validateType › validateType(\"text1\", stringiiii): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("text1"), s("stringiiii")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(undefined, stringiiii): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_1() {
    let test = "validateType › validateType(undefined, stringiiii): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[V::Undef, s("stringiiii")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("text1", string): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_2() {
    let test = "validateType › validateType(\"text1\", string): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("text1"), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(undefined, string): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_3() {
    let test = "validateType › validateType(undefined, string): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[V::Undef, s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("1", string): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_4() {
    let test = "validateType › validateType(\"1\", string): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("1"), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(1, string): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_5() {
    let test = "validateType › validateType(1, string): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[n(1.0), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(null, string): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_6() {
    let test = "validateType › validateType(null, string): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[V::Null, s("string")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(1, number): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_7() {
    let test = "validateType › validateType(1, number): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[n(1.0), s("number")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(1.1, number): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_8() {
    let test = "validateType › validateType(1.1, number): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[n(1.1), s("number")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("1", number): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_9() {
    let test = "validateType › validateType(\"1\", number): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("1"), s("number")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(1, integer): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_10() {
    let test = "validateType › validateType(1, integer): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[n(1.0), s("integer")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(1.1, integer): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_11() {
    let test = "validateType › validateType(1.1, integer): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[n(1.1), s("integer")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("1", integer): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_12() {
    let test = "validateType › validateType(\"1\", integer): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("1"), s("integer")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(true, boolean): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_13() {
    let test = "validateType › validateType(true, boolean): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[V::Bool(true), s("boolean")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(false, boolean): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_14() {
    let test = "validateType › validateType(false, boolean): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[V::Bool(false), s("boolean")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(0, boolean): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_15() {
    let test = "validateType › validateType(0, boolean): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[n(0.0), s("boolean")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("0", boolean): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_16() {
    let test = "validateType › validateType(\"0\", boolean): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("0"), s("boolean")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType([], boolean): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_17() {
    let test = "validateType › validateType([], boolean): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[arr(vec![]), s("boolean")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType([], array): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_18() {
    let test = "validateType › validateType([], array): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[arr(vec![]), s("array")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType({"$port":"immutable.List","args":[[]]}, array): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_19() {
    let test = "validateType › validateType({\"$port\":\"immutable.List\",\"args\":[[]]}, array): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[port_call("immutable.List", &[arr(vec![])])?, s("array")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("text", array): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_20() {
    let test = "validateType › validateType(\"text\", array): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("text"), s("array")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType({}, array): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_21() {
    let test = "validateType › validateType({}, array): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[obj(vec![]), s("array")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType({}, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_22() {
    let test = "validateType › validateType({}, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[obj(vec![]), s("object")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(undefined, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_23() {
    let test = "validateType › validateType(undefined, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[V::Undef, s("object")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType({"$port":"immutable.Map","args":[{}]}, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_24() {
    let test = "validateType › validateType({\"$port\":\"immutable.Map\",\"args\":[{}]}, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[port_call("immutable.Map", &[obj(vec![])])?, s("object")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType({"$port":"immutable.OrderedMap","args":[{}]}, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_25() {
    let test = "validateType › validateType({\"$port\":\"immutable.OrderedMap\",\"args\":[{}]}, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[port_call("immutable.OrderedMap", &[obj(vec![])])?, s("object")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("text", object): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_26() {
    let test = "validateType › validateType(\"text\", object): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("text"), s("object")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType([], object): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_27() {
    let test = "validateType › validateType([], object): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[arr(vec![]), s("object")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType(null, null): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_28() {
    let test = "validateType › validateType(null, null): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[V::Null, s("null")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateType › validateType("null", null): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_29() {
    let test = "validateType › validateType(\"null\", null): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateType", &[s("null"), s("null")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes("text1", string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_133() {
    let test = "validateTypes › validateTypes(\"text1\", string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[s("text1"), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(2, string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_1() {
    let test = "validateTypes › validateTypes(2, string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[n(2.0), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(undefined, string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_2() {
    let test = "validateTypes › validateTypes(undefined, string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[V::Undef, s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(false, string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_3() {
    let test = "validateTypes › validateTypes(false, string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[V::Bool(false), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes("2", string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_4() {
    let test = "validateTypes › validateTypes(\"2\", string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[s("2"), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(false, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_5() {
    let test = "validateTypes › validateTypes(false, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[V::Bool(false), port_call("immutable.List", &[arr(vec![s("string")])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes("2", [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_6() {
    let test = "validateTypes › validateTypes(\"2\", [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[s("2"), port_call("immutable.List", &[arr(vec![s("string")])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(false, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_7() {
    let test = "validateTypes › validateTypes(false, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[V::Bool(false), port_call("immutable.List", &[arr(vec![s("string"), s("null")])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(false, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_8() {
    let test = "validateTypes › validateTypes(false, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[V::Bool(false), port_call("immutable.List", &[arr(vec![s("null"), s("string")])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes("2", [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_9() {
    let test = "validateTypes › validateTypes(\"2\", [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[s("2"), port_call("immutable.List", &[arr(vec![s("string"), s("null")])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes("2", [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_10() {
    let test = "validateTypes › validateTypes(\"2\", [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[s("2"), port_call("immutable.List", &[arr(vec![s("null"), s("string")])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(null, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_11() {
    let test = "validateTypes › validateTypes(null, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[V::Null, port_call("immutable.List", &[arr(vec![s("string"), s("null")])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateTypes › validateTypes(null, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_12() {
    let test = "validateTypes › validateTypes(null, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("TypeValidator_validateTypes", &[V::Null, port_call("immutable.List", &[arr(vec![s("null"), s("string")])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:6)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_6() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:6)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[s("text1"), s("text1")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:7)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_7() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:7)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[s("text1"), s("text2")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:9)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_9() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:9)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[n(1.0), n(1.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:10)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_10() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[n(1.0), n(2.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:12)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_12() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[V::Bool(true), V::Bool(true)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:13)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_13() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:13)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[V::Bool(true), V::Bool(false)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:15)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_15() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:15)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[V::Null, V::Null])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:16)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_16() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[V::Null, s("null")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:18)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_18() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0))]), obj(vec![("a", n(1.0))])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:19)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_19() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0))]), obj(vec![("a", n(2.0))])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:20)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_20() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:20)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0)), ("b", V::Bool(true))]), obj(vec![("a", n(1.0)), ("b", V::Bool(true))])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:21)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_21() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:21)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0)), ("b", V::Bool(true))]), obj(vec![("b", V::Bool(true)), ("a", n(1.0))])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:23)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_23() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:23)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0)), ("b", obj(vec![("c", V::Bool(true))]))]), obj(vec![("a", n(1.0)), ("b", obj(vec![("c", V::Bool(true))]))])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:25)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_25() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:25)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[arr(vec![n(1.0), n(2.0)]), arr(vec![n(1.0), n(2.0)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:26)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_26() {
    let test = "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorConst_validateConst", &[arr(vec![n(1.0), n(2.0)]), arr(vec![n(2.0), n(1.0)])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_183() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, s("text1")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_1() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, s("text3")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_2() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, s("text1")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_3() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, s("text3")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_4() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, s("text1")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_5() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, s("text3")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_6() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![V::Null])])?, V::Null])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_7() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![V::Null])])?, V::Null])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2",null]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_8() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\",null]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2"), V::Null])])?, s("text1")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2",null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_9() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\",null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2"), V::Null])])?, V::Null])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_10() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![s("text1"), s("text2")])])?, s("text3")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum(["text1","text2"], "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_11() {
    let test = "validateEnum › validateEnum([\"text1\",\"text2\"], \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![s("text1"), s("text2")]), s("text1")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum(["text1","text2"], "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_12() {
    let test = "validateEnum › validateEnum([\"text1\",\"text2\"], \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![s("text1"), s("text2")]), s("text3")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 1): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_13() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 1): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?, n(1.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 3): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_14() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 3): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?, n(3.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 1): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_15() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 1): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?, n(1.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 3): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_16() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 3): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?, n(3.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[true]]}, true): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_17() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[true]]}, true): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![V::Bool(true)])])?, V::Bool(true)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[true]]}, false): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_18() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[true]]}, false): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![V::Bool(true)])])?, V::Bool(false)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_19() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![V::Null])])?, V::Null])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, "null"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_20() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, \"null\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![V::Null])])?, s("null")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[]]}, []): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_21() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[]]}, []): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![])])?, arr(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([], []): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_22() {
    let test = "validateEnum › validateEnum([], []): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![]), arr(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[[]]}]]}, []): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_23() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[]]}]]}, []): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.List", &[arr(vec![])])?])])?, arr(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([[]], []): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_24() {
    let test = "validateEnum › validateEnum([[]], []): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![arr(vec![])]), arr(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, ["a","b"]): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_25() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [\"a\",\"b\"]): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?])])?, arr(vec![s("a"), s("b")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, ["b","a"]): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_26() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [\"b\",\"a\"]): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?])])?, arr(vec![s("b"), s("a")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, [1,2]): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_27() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [1,2]): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?])])?, arr(vec![n(1.0), n(2.0)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, [2,1]): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_28() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [2,1]): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?])])?, arr(vec![n(2.0), n(1.0)])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([["a","b"]], ["a","b"]): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_29() {
    let test = "validateEnum › validateEnum([[\"a\",\"b\"]], [\"a\",\"b\"]): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![arr(vec![s("a"), s("b")])]), arr(vec![s("a"), s("b")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([["a","b"]], ["b","a"]): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_30() {
    let test = "validateEnum › validateEnum([[\"a\",\"b\"]], [\"b\",\"a\"]): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![arr(vec![s("a"), s("b")])]), arr(vec![s("b"), s("a")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([{}], {}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_31() {
    let test = "validateEnum › validateEnum([{}], {}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![obj(vec![])]), obj(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([], {}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_32() {
    let test = "validateEnum › validateEnum([], {}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![]), obj(vec![])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([{"a":1},{"b":2}], {"a":1}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_33() {
    let test = "validateEnum › validateEnum([{\"a\":1},{\"b\":2}], {\"a\":1}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![obj(vec![("a", n(1.0))]), obj(vec![("b", n(2.0))])]), obj(vec![("a", n(1.0))])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum([{"a":1},{"b":2}], {"b":2}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_34() {
    let test = "validateEnum › validateEnum([{\"a\":1},{\"b\":2}], {\"b\":2}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[arr(vec![obj(vec![("a", n(1.0))]), obj(vec![("b", n(2.0))])]), obj(vec![("b", n(2.0))])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_35() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])])?, port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"c":3,"d":4}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_36() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"c\":3,\"d\":4}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])])?, port_call("immutable.OrderedMap", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"d":4,"c":3}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_37() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"d\":4,\"c\":3}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])])?, port_call("immutable.OrderedMap", &[obj(vec![("d", n(4.0)), ("c", n(3.0))])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.Map","args":[{"c":3,"d":4}]}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_38() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.Map","args":[{"a":1,"b":2}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_39() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.Map\",\"args\":[{\"a\":1,\"b\":2}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])])?, port_call("immutable.Map", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"b":2,"a":1}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_40() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"b\":2,\"a\":1}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])])?, port_call("immutable.OrderedMap", &[obj(vec![("b", n(2.0)), ("a", n(1.0))])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.Map","args":[{"d":4,"c":3}]}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_41() {
    let test = "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.Map\",\"args\":[{\"d\":4,\"c\":3}]}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("valueValidatorEnum_validateEnum", &[port_call("immutable.List", &[arr(vec![port_call("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])?, port_call("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])?])])?, port_call("immutable.Map", &[obj(vec![("d", n(4.0)), ("c", n(3.0))])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}
