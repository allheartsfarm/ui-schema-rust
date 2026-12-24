//! The unit tests of `@ui-schema/json-schema` that call one export and check its answer, translated to Rust.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
mod support;
use support::*;

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_50() {
    to_strict_equal(call("getValueType_getValueType", &[s("lorem")]), s("string"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_1() {
    to_strict_equal(call("getValueType_getValueType", &[n(1.0)]), s("number"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_2() {
    to_strict_equal(call("getValueType_getValueType", &[V::Bool(true)]), s("boolean"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_3() {
    to_strict_equal(call("getValueType_getValueType", &[obj(vec![])]), s("object"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_4() {
    to_strict_equal(call("getValueType_getValueType", &[arr(vec![])]), s("array"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_5() {
    to_strict_equal(call("getValueType_getValueType", &[port("immutable.Map", &[obj(vec![])])]), s("object"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_6() {
    to_strict_equal(call("getValueType_getValueType", &[port("immutable.OrderedMap", &[obj(vec![])])]), s("object"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// getValueType › getValueType($value): $expected
/// (packages/json-schema/src/Validator/getValueType.test.ts:50)
#[test]
fn get_value_type__validator_getvaluetype_line_7() {
    to_strict_equal(call("getValueType_getValueType", &[port("immutable.List", &[arr(vec![])])]), s("array"), "getValueType › getValueType($value): $expected (packages/json-schema/src/Validator/getValueType.test.ts:50)");
}

/// validateEmail › validateEmail(demo@example.org): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_56() {
    to_be(call("EmailValidator_validateEmail", &[s("demo@example.org")]), V::Bool(true), "validateEmail › validateEmail(demo@example.org): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo@example.org.de.tld): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_1() {
    to_be(call("EmailValidator_validateEmail", &[s("demo@example.org.de.tld")]), V::Bool(true), "validateEmail › validateEmail(demo@example.org.de.tld): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo.some@example.org.de.tld): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_2() {
    to_be(call("EmailValidator_validateEmail", &[s("demo.some@example.org.de.tld")]), V::Bool(true), "validateEmail › validateEmail(demo.some@example.org.de.tld): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo.some292@example.org.de.tld): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_3() {
    to_be(call("EmailValidator_validateEmail", &[s("demo.some292@example.org.de.tld")]), V::Bool(true), "validateEmail › validateEmail(demo.some292@example.org.de.tld): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(92demo.some_234-23@example.org): true
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_4() {
    to_be(call("EmailValidator_validateEmail", &[s("92demo.some_234-23@example.org")]), V::Bool(true), "validateEmail › validateEmail(92demo.some_234-23@example.org): true (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(92demo.some_234-23@example.o): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_5() {
    to_be(call("EmailValidator_validateEmail", &[s("92demo.some_234-23@example.o")]), V::Bool(false), "validateEmail › validateEmail(92demo.some_234-23@example.o): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo@example): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_6() {
    to_be(call("EmailValidator_validateEmail", &[s("demo@example")]), V::Bool(false), "validateEmail › validateEmail(demo@example): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo.de@example): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_7() {
    to_be(call("EmailValidator_validateEmail", &[s("demo.de@example")]), V::Bool(false), "validateEmail › validateEmail(demo.de@example): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo@example,org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_8() {
    to_be(call("EmailValidator_validateEmail", &[s("demo@example,org")]), V::Bool(false), "validateEmail › validateEmail(demo@example,org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo,dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_9() {
    to_be(call("EmailValidator_validateEmail", &[s("demo,dee@example.org")]), V::Bool(false), "validateEmail › validateEmail(demo,dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo@,dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_10() {
    to_be(call("EmailValidator_validateEmail", &[s("demo@,dee@example.org")]), V::Bool(false), "validateEmail › validateEmail(demo@,dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo@dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_11() {
    to_be(call("EmailValidator_validateEmail", &[s("demo@dee@example.org")]), V::Bool(false), "validateEmail › validateEmail(demo@dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo..dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_12() {
    to_be(call("EmailValidator_validateEmail", &[s("demo..dee@example.org")]), V::Bool(false), "validateEmail › validateEmail(demo..dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo(dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_13() {
    to_be(call("EmailValidator_validateEmail", &[s("demo(dee@example.org")]), V::Bool(false), "validateEmail › validateEmail(demo(dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validateEmail › validateEmail(demo)dee@example.org): false
/// (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)
#[test]
fn validate_email__validators_emailvalidator_emailvalidator_line_14() {
    to_be(call("EmailValidator_validateEmail", &[s("demo)dee@example.org")]), V::Bool(false), "validateEmail › validateEmail(demo)dee@example.org): false (packages/json-schema/src/Validators/EmailValidator/EmailValidator.test.ts:56)");
}

/// validatePattern › validatePattern("blabla", "^[bla]*$", true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_16() {
    to_be(call("PatternValidator_validatePattern", &[s("blabla"), s("^[bla]*$")]), V::Bool(true), "validatePattern › validatePattern(\"blabla\", \"^[bla]*$\", true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern("wawawa", "^[bla]*$", false): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_1() {
    to_be(call("PatternValidator_validatePattern", &[s("wawawa"), s("^[bla]*$")]), V::Bool(false), "validatePattern › validatePattern(\"wawawa\", \"^[bla]*$\", false): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern("wawawa", undefined, true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_2() {
    to_be(call("PatternValidator_validatePattern", &[s("wawawa"), undef()]), V::Bool(true), "validatePattern › validatePattern(\"wawawa\", undefined, true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern("wawawa", undefined, true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_3() {
    to_be(call("PatternValidator_validatePattern", &[s("wawawa"), undef()]), V::Bool(true), "validatePattern › validatePattern(\"wawawa\", undefined, true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern("wawawa", "^[bla]*$", false): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_4() {
    to_be(call("PatternValidator_validatePattern", &[s("wawawa"), s("^[bla]*$")]), V::Bool(false), "validatePattern › validatePattern(\"wawawa\", \"^[bla]*$\", false): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern("wawawa", "^[bla]*$", false): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_5() {
    to_be(call("PatternValidator_validatePattern", &[s("wawawa"), s("^[bla]*$")]), V::Bool(false), "validatePattern › validatePattern(\"wawawa\", \"^[bla]*$\", false): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern(122, "^[bla]*$", true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_6() {
    to_be(call("PatternValidator_validatePattern", &[n(122.0), s("^[bla]*$")]), V::Bool(true), "validatePattern › validatePattern(122, \"^[bla]*$\", true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern([], "^[bla]*$", true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_7() {
    to_be(call("PatternValidator_validatePattern", &[arr(vec![]), s("^[bla]*$")]), V::Bool(true), "validatePattern › validatePattern([], \"^[bla]*$\", true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// validatePattern › validatePattern([], undefined, true): undefined
/// (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)
#[test]
fn validate_pattern__validators_patternvalidator_patternvalidator_line_8() {
    to_be(call("PatternValidator_validatePattern", &[arr(vec![]), undef()]), V::Bool(true), "validatePattern › validatePattern([], undefined, true): undefined (packages/json-schema/src/Validators/PatternValidator/PatternValidator.test.ts:16)");
}

/// checkValueExists › checkValueExists("text1", string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_29() {
    to_be(call("RequiredValidator_checkValueExists", &[s("string"), s("text1")]), V::Bool(true), "checkValueExists › checkValueExists(\"text1\", string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists("", string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_1() {
    to_be(call("RequiredValidator_checkValueExists", &[s("string"), s("")]), V::Bool(false), "checkValueExists › checkValueExists(\"\", string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(undefined, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_2() {
    to_be(call("RequiredValidator_checkValueExists", &[s("string"), undef()]), V::Bool(false), "checkValueExists › checkValueExists(undefined, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(0, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_3() {
    to_be(call("RequiredValidator_checkValueExists", &[s("string"), n(0.0)]), V::Bool(true), "checkValueExists › checkValueExists(0, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(true, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_4() {
    to_be(call("RequiredValidator_checkValueExists", &[s("string"), V::Bool(true)]), V::Bool(true), "checkValueExists › checkValueExists(true, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists([], string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_5() {
    to_be(call("RequiredValidator_checkValueExists", &[s("string"), arr(vec![])]), V::Bool(true), "checkValueExists › checkValueExists([], string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists({}, string)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_6() {
    to_be(call("RequiredValidator_checkValueExists", &[s("string"), obj(vec![])]), V::Bool(true), "checkValueExists › checkValueExists({}, string) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(0, number)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_7() {
    to_be(call("RequiredValidator_checkValueExists", &[s("number"), n(0.0)]), V::Bool(true), "checkValueExists › checkValueExists(0, number) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists("", number)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_8() {
    to_be(call("RequiredValidator_checkValueExists", &[s("number"), s("")]), V::Bool(false), "checkValueExists › checkValueExists(\"\", number) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists("", number)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_9() {
    to_be(call("RequiredValidator_checkValueExists", &[s("number"), s("")]), V::Bool(false), "checkValueExists › checkValueExists(\"\", number) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(0, integer)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_10() {
    to_be(call("RequiredValidator_checkValueExists", &[s("integer"), n(0.0)]), V::Bool(true), "checkValueExists › checkValueExists(0, integer) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists("", integer)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_11() {
    to_be(call("RequiredValidator_checkValueExists", &[s("integer"), s("")]), V::Bool(false), "checkValueExists › checkValueExists(\"\", integer) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists("", integer)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_12() {
    to_be(call("RequiredValidator_checkValueExists", &[s("integer"), s("")]), V::Bool(false), "checkValueExists › checkValueExists(\"\", integer) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(true, boolean)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_13() {
    to_be(call("RequiredValidator_checkValueExists", &[s("boolean"), V::Bool(true)]), V::Bool(true), "checkValueExists › checkValueExists(true, boolean) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(false, boolean)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_14() {
    to_be(call("RequiredValidator_checkValueExists", &[s("boolean"), V::Bool(false)]), V::Bool(true), "checkValueExists › checkValueExists(false, boolean) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(undefined, boolean)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_15() {
    to_be(call("RequiredValidator_checkValueExists", &[s("boolean"), undef()]), V::Bool(false), "checkValueExists › checkValueExists(undefined, boolean) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists([], array)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_16() {
    to_be(call("RequiredValidator_checkValueExists", &[s("array"), arr(vec![])]), V::Bool(true), "checkValueExists › checkValueExists([], array) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists("", array)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_17() {
    to_be(call("RequiredValidator_checkValueExists", &[s("array"), s("")]), V::Bool(true), "checkValueExists › checkValueExists(\"\", array) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(undefined, array)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_18() {
    to_be(call("RequiredValidator_checkValueExists", &[s("array"), undef()]), V::Bool(false), "checkValueExists › checkValueExists(undefined, array) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists({}, object)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_19() {
    to_be(call("RequiredValidator_checkValueExists", &[s("object"), obj(vec![])]), V::Bool(true), "checkValueExists › checkValueExists({}, object) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists("", object)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_20() {
    to_be(call("RequiredValidator_checkValueExists", &[s("object"), s("")]), V::Bool(true), "checkValueExists › checkValueExists(\"\", object) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// checkValueExists › checkValueExists(undefined, object)
/// (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)
#[test]
fn check_value_exists__validators_requiredvalidator_requiredvalidator_line_21() {
    to_be(call("RequiredValidator_checkValueExists", &[s("object"), undef()]), V::Bool(false), "checkValueExists › checkValueExists(undefined, object) (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.test.ts:29)");
}

/// validateType › validateType("text1", stringiiii): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_46() {
    to_be(call("TypeValidator_validateType", &[s("text1"), s("stringiiii")]), V::Bool(false), "validateType › validateType(\"text1\", stringiiii): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(undefined, stringiiii): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_1() {
    to_be(call("TypeValidator_validateType", &[undef(), s("stringiiii")]), V::Bool(true), "validateType › validateType(undefined, stringiiii): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("text1", string): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_2() {
    to_be(call("TypeValidator_validateType", &[s("text1"), s("string")]), V::Bool(true), "validateType › validateType(\"text1\", string): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(undefined, string): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_3() {
    to_be(call("TypeValidator_validateType", &[undef(), s("string")]), V::Bool(true), "validateType › validateType(undefined, string): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("1", string): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_4() {
    to_be(call("TypeValidator_validateType", &[s("1"), s("string")]), V::Bool(true), "validateType › validateType(\"1\", string): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(1, string): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_5() {
    to_be(call("TypeValidator_validateType", &[n(1.0), s("string")]), V::Bool(false), "validateType › validateType(1, string): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(null, string): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_6() {
    to_be(call("TypeValidator_validateType", &[V::Null, s("string")]), V::Bool(false), "validateType › validateType(null, string): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(1, number): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_7() {
    to_be(call("TypeValidator_validateType", &[n(1.0), s("number")]), V::Bool(true), "validateType › validateType(1, number): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(1.1, number): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_8() {
    to_be(call("TypeValidator_validateType", &[n(1.1), s("number")]), V::Bool(true), "validateType › validateType(1.1, number): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("1", number): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_9() {
    to_be(call("TypeValidator_validateType", &[s("1"), s("number")]), V::Bool(false), "validateType › validateType(\"1\", number): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(1, integer): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_10() {
    to_be(call("TypeValidator_validateType", &[n(1.0), s("integer")]), V::Bool(true), "validateType › validateType(1, integer): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(1.1, integer): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_11() {
    to_be(call("TypeValidator_validateType", &[n(1.1), s("integer")]), V::Bool(false), "validateType › validateType(1.1, integer): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("1", integer): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_12() {
    to_be(call("TypeValidator_validateType", &[s("1"), s("integer")]), V::Bool(false), "validateType › validateType(\"1\", integer): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(true, boolean): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_13() {
    to_be(call("TypeValidator_validateType", &[V::Bool(true), s("boolean")]), V::Bool(true), "validateType › validateType(true, boolean): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(false, boolean): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_14() {
    to_be(call("TypeValidator_validateType", &[V::Bool(false), s("boolean")]), V::Bool(true), "validateType › validateType(false, boolean): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(0, boolean): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_15() {
    to_be(call("TypeValidator_validateType", &[n(0.0), s("boolean")]), V::Bool(false), "validateType › validateType(0, boolean): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("0", boolean): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_16() {
    to_be(call("TypeValidator_validateType", &[s("0"), s("boolean")]), V::Bool(false), "validateType › validateType(\"0\", boolean): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType([], boolean): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_17() {
    to_be(call("TypeValidator_validateType", &[arr(vec![]), s("boolean")]), V::Bool(false), "validateType › validateType([], boolean): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType([], array): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_18() {
    to_be(call("TypeValidator_validateType", &[arr(vec![]), s("array")]), V::Bool(true), "validateType › validateType([], array): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType({"$port":"immutable.List","args":[[]]}, array): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_19() {
    to_be(call("TypeValidator_validateType", &[port("immutable.List", &[arr(vec![])]), s("array")]), V::Bool(true), "validateType › validateType({\"$port\":\"immutable.List\",\"args\":[[]]}, array): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("text", array): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_20() {
    to_be(call("TypeValidator_validateType", &[s("text"), s("array")]), V::Bool(false), "validateType › validateType(\"text\", array): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType({}, array): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_21() {
    to_be(call("TypeValidator_validateType", &[obj(vec![]), s("array")]), V::Bool(false), "validateType › validateType({}, array): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType({}, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_22() {
    to_be(call("TypeValidator_validateType", &[obj(vec![]), s("object")]), V::Bool(true), "validateType › validateType({}, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(undefined, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_23() {
    to_be(call("TypeValidator_validateType", &[undef(), s("object")]), V::Bool(true), "validateType › validateType(undefined, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType({"$port":"immutable.Map","args":[{}]}, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_24() {
    to_be(call("TypeValidator_validateType", &[port("immutable.Map", &[obj(vec![])]), s("object")]), V::Bool(true), "validateType › validateType({\"$port\":\"immutable.Map\",\"args\":[{}]}, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType({"$port":"immutable.OrderedMap","args":[{}]}, object): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_25() {
    to_be(call("TypeValidator_validateType", &[port("immutable.OrderedMap", &[obj(vec![])]), s("object")]), V::Bool(true), "validateType › validateType({\"$port\":\"immutable.OrderedMap\",\"args\":[{}]}, object): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("text", object): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_26() {
    to_be(call("TypeValidator_validateType", &[s("text"), s("object")]), V::Bool(false), "validateType › validateType(\"text\", object): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType([], object): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_27() {
    to_be(call("TypeValidator_validateType", &[arr(vec![]), s("object")]), V::Bool(false), "validateType › validateType([], object): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType(null, null): true
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_28() {
    to_be(call("TypeValidator_validateType", &[V::Null, s("null")]), V::Bool(true), "validateType › validateType(null, null): true (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateType › validateType("null", null): false
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)
#[test]
fn validate_type__validators_typevalidator_typevalidator_line_29() {
    to_be(call("TypeValidator_validateType", &[s("null"), s("null")]), V::Bool(false), "validateType › validateType(\"null\", null): false (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:46)");
}

/// validateTypes › validateTypes("text1", string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_133() {
    to_be(call("TypeValidator_validateTypes", &[s("text1"), s("string")]), V::Bool(true), "validateTypes › validateTypes(\"text1\", string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(2, string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_1() {
    to_be(call("TypeValidator_validateTypes", &[n(2.0), s("string")]), V::Bool(false), "validateTypes › validateTypes(2, string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(undefined, string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_2() {
    to_be(call("TypeValidator_validateTypes", &[undef(), s("string")]), V::Bool(true), "validateTypes › validateTypes(undefined, string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(false, string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_3() {
    to_be(call("TypeValidator_validateTypes", &[V::Bool(false), s("string")]), V::Bool(false), "validateTypes › validateTypes(false, string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes("2", string)
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_4() {
    to_be(call("TypeValidator_validateTypes", &[s("2"), s("string")]), V::Bool(true), "validateTypes › validateTypes(\"2\", string) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(false, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_5() {
    to_be(call("TypeValidator_validateTypes", &[V::Bool(false), port("immutable.List", &[arr(vec![s("string")])])]), V::Bool(false), "validateTypes › validateTypes(false, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes("2", [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_6() {
    to_be(call("TypeValidator_validateTypes", &[s("2"), port("immutable.List", &[arr(vec![s("string")])])]), V::Bool(true), "validateTypes › validateTypes(\"2\", [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(false, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_7() {
    to_be(call("TypeValidator_validateTypes", &[V::Bool(false), port("immutable.List", &[arr(vec![s("string"), s("null")])])]), V::Bool(false), "validateTypes › validateTypes(false, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(false, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_8() {
    to_be(call("TypeValidator_validateTypes", &[V::Bool(false), port("immutable.List", &[arr(vec![s("null"), s("string")])])]), V::Bool(false), "validateTypes › validateTypes(false, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes("2", [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_9() {
    to_be(call("TypeValidator_validateTypes", &[s("2"), port("immutable.List", &[arr(vec![s("string"), s("null")])])]), V::Bool(true), "validateTypes › validateTypes(\"2\", [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes("2", [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_10() {
    to_be(call("TypeValidator_validateTypes", &[s("2"), port("immutable.List", &[arr(vec![s("null"), s("string")])])]), V::Bool(true), "validateTypes › validateTypes(\"2\", [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(null, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_11() {
    to_be(call("TypeValidator_validateTypes", &[V::Null, port("immutable.List", &[arr(vec![s("string"), s("null")])])]), V::Bool(true), "validateTypes › validateTypes(null, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateTypes › validateTypes(null, [object Object])
/// (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)
#[test]
fn validate_types__validators_typevalidator_typevalidator_line_12() {
    to_be(call("TypeValidator_validateTypes", &[V::Null, port("immutable.List", &[arr(vec![s("null"), s("string")])])]), V::Bool(true), "validateTypes › validateTypes(null, [object Object]) (packages/json-schema/src/Validators/TypeValidator/TypeValidator.test.ts:133)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:6)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_6() {
    to_be(call("valueValidatorConst_validateConst", &[s("text1"), s("text1")]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:6)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:7)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_7() {
    to_be(call("valueValidatorConst_validateConst", &[s("text1"), s("text2")]), V::Bool(false), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:7)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:9)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_9() {
    to_be(call("valueValidatorConst_validateConst", &[n(1.0), n(1.0)]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:9)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:10)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_10() {
    to_be(call("valueValidatorConst_validateConst", &[n(1.0), n(2.0)]), V::Bool(false), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:10)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:12)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_12() {
    to_be(call("valueValidatorConst_validateConst", &[V::Bool(true), V::Bool(true)]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:12)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:13)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_13() {
    to_be(call("valueValidatorConst_validateConst", &[V::Bool(true), V::Bool(false)]), V::Bool(false), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:13)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:15)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_15() {
    to_be(call("valueValidatorConst_validateConst", &[V::Null, V::Null]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:15)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:16)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_16() {
    to_be(call("valueValidatorConst_validateConst", &[V::Null, s("null")]), V::Bool(false), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:16)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:18)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_18() {
    to_be(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0))]), obj(vec![("a", n(1.0))])]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:18)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:19)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_19() {
    to_be(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0))]), obj(vec![("a", n(2.0))])]), V::Bool(false), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:19)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:20)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_20() {
    to_be(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0)), ("b", V::Bool(true))]), obj(vec![("a", n(1.0)), ("b", V::Bool(true))])]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:20)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:21)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_21() {
    to_be(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0)), ("b", V::Bool(true))]), obj(vec![("b", V::Bool(true)), ("a", n(1.0))])]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:21)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:23)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_23() {
    to_be(call("valueValidatorConst_validateConst", &[obj(vec![("a", n(1.0)), ("b", obj(vec![("c", V::Bool(true))]))]), obj(vec![("a", n(1.0)), ("b", obj(vec![("c", V::Bool(true))]))])]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:23)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:25)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_25() {
    to_be(call("valueValidatorConst_validateConst", &[arr(vec![n(1.0), n(2.0)]), arr(vec![n(1.0), n(2.0)])]), V::Bool(true), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:25)");
}

/// validateConst › validateConst
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:26)
#[test]
fn validate_const__validators_valuevalidator_valuevalidator_const_line_26() {
    to_be(call("valueValidatorConst_validateConst", &[arr(vec![n(1.0), n(2.0)]), arr(vec![n(2.0), n(1.0)])]), V::Bool(false), "validateConst › validateConst (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Const.test.ts:26)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_183() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2")])]), s("text1")]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_1() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2")])]), s("text3")]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_2() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2")])]), s("text1")]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_3() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2")])]), s("text3")]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_4() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2")])]), s("text1")]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_5() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2")])]), s("text3")]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_6() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![V::Null])]), V::Null]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_7() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![V::Null])]), V::Null]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2",null]]}, "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_8() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2"), V::Null])]), s("text1")]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\",null]]}, \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2",null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_9() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2"), V::Null])]), V::Null]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\",null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[["text1","text2"]]}, "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_10() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![s("text1"), s("text2")])]), s("text3")]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[\"text1\",\"text2\"]]}, \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum(["text1","text2"], "text1"): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_11() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![s("text1"), s("text2")]), s("text1")]), V::Bool(true), "validateEnum › validateEnum([\"text1\",\"text2\"], \"text1\"): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum(["text1","text2"], "text3"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_12() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![s("text1"), s("text2")]), s("text3")]), V::Bool(false), "validateEnum › validateEnum([\"text1\",\"text2\"], \"text3\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 1): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_13() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![n(1.0), n(2.0)])]), n(1.0)]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 1): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 3): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_14() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![n(1.0), n(2.0)])]), n(3.0)]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 3): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 1): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_15() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![n(1.0), n(2.0)])]), n(1.0)]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 1): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[1,2]]}, 3): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_16() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![n(1.0), n(2.0)])]), n(3.0)]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[1,2]]}, 3): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[true]]}, true): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_17() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![V::Bool(true)])]), V::Bool(true)]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[true]]}, true): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[true]]}, false): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_18() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![V::Bool(true)])]), V::Bool(false)]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[true]]}, false): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, null): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_19() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![V::Null])]), V::Null]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, null): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[null]]}, "null"): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_20() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![V::Null])]), s("null")]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[null]]}, \"null\"): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[]]}, []): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_21() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![])]), arr(vec![])]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[]]}, []): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([], []): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_22() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![]), arr(vec![])]), V::Bool(false), "validateEnum › validateEnum([], []): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[[]]}]]}, []): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_23() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.List", &[arr(vec![])])])]), arr(vec![])]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[]]}]]}, []): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([[]], []): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_24() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![arr(vec![])]), arr(vec![])]), V::Bool(true), "validateEnum › validateEnum([[]], []): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, ["a","b"]): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_25() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.List", &[arr(vec![s("a"), s("b")])]), port("immutable.List", &[arr(vec![n(1.0), n(2.0)])])])]), arr(vec![s("a"), s("b")])]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [\"a\",\"b\"]): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, ["b","a"]): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_26() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.List", &[arr(vec![s("a"), s("b")])]), port("immutable.List", &[arr(vec![n(1.0), n(2.0)])])])]), arr(vec![s("b"), s("a")])]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [\"b\",\"a\"]): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, [1,2]): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_27() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.List", &[arr(vec![s("a"), s("b")])]), port("immutable.List", &[arr(vec![n(1.0), n(2.0)])])])]), arr(vec![n(1.0), n(2.0)])]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [1,2]): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.List","args":[["a","b"]]},{"$port":"immutable.List","args":[[1,2]]}]]}, [2,1]): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_28() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.List", &[arr(vec![s("a"), s("b")])]), port("immutable.List", &[arr(vec![n(1.0), n(2.0)])])])]), arr(vec![n(2.0), n(1.0)])]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]},{\"$port\":\"immutable.List\",\"args\":[[1,2]]}]]}, [2,1]): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([["a","b"]], ["a","b"]): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_29() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![arr(vec![s("a"), s("b")])]), arr(vec![s("a"), s("b")])]), V::Bool(true), "validateEnum › validateEnum([[\"a\",\"b\"]], [\"a\",\"b\"]): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([["a","b"]], ["b","a"]): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_30() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![arr(vec![s("a"), s("b")])]), arr(vec![s("b"), s("a")])]), V::Bool(false), "validateEnum › validateEnum([[\"a\",\"b\"]], [\"b\",\"a\"]): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([{}], {}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_31() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![obj(vec![])]), obj(vec![])]), V::Bool(true), "validateEnum › validateEnum([{}], {}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([], {}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_32() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![]), obj(vec![])]), V::Bool(false), "validateEnum › validateEnum([], {}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([{"a":1},{"b":2}], {"a":1}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_33() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![obj(vec![("a", n(1.0))]), obj(vec![("b", n(2.0))])]), obj(vec![("a", n(1.0))])]), V::Bool(true), "validateEnum › validateEnum([{\"a\":1},{\"b\":2}], {\"a\":1}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum([{"a":1},{"b":2}], {"b":2}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_34() {
    to_be(call("valueValidatorEnum_validateEnum", &[arr(vec![obj(vec![("a", n(1.0))]), obj(vec![("b", n(2.0))])]), obj(vec![("b", n(2.0))])]), V::Bool(true), "validateEnum › validateEnum([{\"a\":1},{\"b\":2}], {\"b\":2}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_35() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])])]), port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"c":3,"d":4}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_36() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])])]), port("immutable.OrderedMap", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"c\":3,\"d\":4}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"d":4,"c":3}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_37() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])])]), port("immutable.OrderedMap", &[obj(vec![("d", n(4.0)), ("c", n(3.0))])])]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"d\":4,\"c\":3}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.Map","args":[{"c":3,"d":4}]}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_38() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.Map","args":[{"a":1,"b":2}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_39() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])])]), port("immutable.Map", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])])]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.Map\",\"args\":[{\"a\":1,\"b\":2}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.OrderedMap","args":[{"b":2,"a":1}]}): false
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_40() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])])]), port("immutable.OrderedMap", &[obj(vec![("b", n(2.0)), ("a", n(1.0))])])]), V::Bool(false), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.OrderedMap\",\"args\":[{\"b\":2,\"a\":1}]}): false (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}

/// validateEnum › validateEnum({"$port":"immutable.List","args":[[{"$port":"immutable.OrderedMap","args":[{"a":1,"b":2}]},{"$port":"immutable.Map","args":[{"c":3,"d":4}]}]]}, {"$port":"immutable.Map","args":[{"d":4,"c":3}]}): true
/// (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)
#[test]
fn validate_enum__validators_valuevalidator_valuevalidator_enum_line_41() {
    to_be(call("valueValidatorEnum_validateEnum", &[port("immutable.List", &[arr(vec![port("immutable.OrderedMap", &[obj(vec![("a", n(1.0)), ("b", n(2.0))])]), port("immutable.Map", &[obj(vec![("c", n(3.0)), ("d", n(4.0))])])])]), port("immutable.Map", &[obj(vec![("d", n(4.0)), ("c", n(3.0))])])]), V::Bool(true), "validateEnum › validateEnum({\"$port\":\"immutable.List\",\"args\":[[{\"$port\":\"immutable.OrderedMap\",\"args\":[{\"a\":1,\"b\":2}]},{\"$port\":\"immutable.Map\",\"args\":[{\"c\":3,\"d\":4}]}]]}, {\"$port\":\"immutable.Map\",\"args\":[{\"d\":4,\"c\":3}]}): true (packages/json-schema/src/Validators/ValueValidator/ValueValidator-Enum.test.ts:183)");
}
