//! The unit tests of `@ui-schema/ui-schema` that call one export and check its answer, translated to Rust.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
mod support;
use support::*;

/// beautifyKey › beautifyKey("user_name", undefined)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_46() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), undef()]), s("User Name"), "beautifyKey › beautifyKey(\"user_name\", undefined) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_1() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user_name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user__name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_2() {
    to_be(call("beautify_beautifyKey", &[s("user__name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user__name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user.name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_3() {
    to_be(call("beautify_beautifyKey", &[s("user.name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user.name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user-name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_4() {
    to_be(call("beautify_beautifyKey", &[s("user-name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user-name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user--name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_5() {
    to_be(call("beautify_beautifyKey", &[s("user--name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user--name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user.-_name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_6() {
    to_be(call("beautify_beautifyKey", &[s("user.-_name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user.-_name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user.-._name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_7() {
    to_be(call("beautify_beautifyKey", &[s("user.-._name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user.-._name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user.-.._name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_8() {
    to_be(call("beautify_beautifyKey", &[s("user.-.._name"), V::Bool(true)]), s("User Name"), "beautifyKey › beautifyKey(\"user.-.._name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(1, true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_9() {
    to_be(call("beautify_beautifyKey", &[n(1.0), V::Bool(true)]), n(1.0), "beautifyKey › beautifyKey(1, true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", false)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_10() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), V::Bool(false)]), s("user_name"), "beautifyKey › beautifyKey(\"user_name\", false) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", 0)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_11() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), n(0.0)]), s("user_name"), "beautifyKey › beautifyKey(\"user_name\", 0) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", )
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_12() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), s("")]), s("user_name"), "beautifyKey › beautifyKey(\"user_name\", ) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", not-implemented)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_13() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), s("not-implemented")]), s("user_name"), "beautifyKey › beautifyKey(\"user_name\", not-implemented) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_NAME", lower)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_14() {
    to_be(call("beautify_beautifyKey", &[s("user_NAME"), s("lower")]), s("user_name"), "beautifyKey › beautifyKey(\"user_NAME\", lower) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_NAME", lower-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_15() {
    to_be(call("beautify_beautifyKey", &[s("user_NAME"), s("lower-beauty")]), s("user name"), "beautifyKey › beautifyKey(\"user_NAME\", lower-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", upper)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_16() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), s("upper")]), s("USER_NAME"), "beautifyKey › beautifyKey(\"user_name\", upper) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", upper-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_17() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), s("upper-beauty")]), s("USER NAME"), "beautifyKey › beautifyKey(\"user_name\", upper-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(10, lower)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_18() {
    to_be(call("beautify_beautifyKey", &[n(10.0), s("lower")]), n(10.0), "beautifyKey › beautifyKey(10, lower) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(10, lower-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_19() {
    to_be(call("beautify_beautifyKey", &[n(10.0), s("lower-beauty")]), n(10.0), "beautifyKey › beautifyKey(10, lower-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(10, upper)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_20() {
    to_be(call("beautify_beautifyKey", &[n(10.0), s("upper")]), n(10.0), "beautifyKey › beautifyKey(10, upper) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(10, upper-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_21() {
    to_be(call("beautify_beautifyKey", &[n(10.0), s("upper-beauty")]), n(10.0), "beautifyKey › beautifyKey(10, upper-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_22() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), s("beauty-text")]), s("User Name"), "beautifyKey › beautifyKey(\"user_name\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("-1", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_23() {
    to_be(call("beautify_beautifyKey", &[s("-1"), s("beauty-text")]), s("-1"), "beautifyKey › beautifyKey(\"-1\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("-1.0", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_24() {
    to_be(call("beautify_beautifyKey", &[s("-1.0"), s("beauty-text")]), s("-1.0"), "beautifyKey › beautifyKey(\"-1.0\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("1.0", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_25() {
    to_be(call("beautify_beautifyKey", &[s("1.0"), s("beauty-text")]), s("1.0"), "beautifyKey › beautifyKey(\"1.0\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("10", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_26() {
    to_be(call("beautify_beautifyKey", &[s("10"), s("beauty-text")]), s("10"), "beautifyKey › beautifyKey(\"10\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_27() {
    to_be(call("beautify_beautifyKey", &[s("no-start"), s("beauty-igno-lead")]), s("No Start"), "beautifyKey › beautifyKey(\"no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(".-_no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_28() {
    to_be(call("beautify_beautifyKey", &[s(".-_no-start"), s("beauty-igno-lead")]), s(".-_No Start"), "beautifyKey › beautifyKey(\".-_no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(".no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_29() {
    to_be(call("beautify_beautifyKey", &[s(".no-start"), s("beauty-igno-lead")]), s(".No Start"), "beautifyKey › beautifyKey(\".no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("-no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_30() {
    to_be(call("beautify_beautifyKey", &[s("-no-start"), s("beauty-igno-lead")]), s("-No Start"), "beautifyKey › beautifyKey(\"-no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("_no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_31() {
    to_be(call("beautify_beautifyKey", &[s("_no-start"), s("beauty-igno-lead")]), s("_No Start"), "beautifyKey › beautifyKey(\"_no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(1, beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_32() {
    to_be(call("beautify_beautifyKey", &[n(1.0), s("beauty-igno-lead")]), n(1.0), "beautifyKey › beautifyKey(1, beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("text", ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_33() {
    to_be(call("beautify_beautifyKey", &[s("text"), s("ol")]), s("text"), "beautifyKey › beautifyKey(\"text\", ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(0, ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_34() {
    to_be(call("beautify_beautifyKey", &[n(0.0), s("ol")]), s("1."), "beautifyKey › beautifyKey(0, ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey(1, ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_35() {
    to_be(call("beautify_beautifyKey", &[n(1.0), s("ol")]), s("2."), "beautifyKey › beautifyKey(1, ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// beautifyKey › beautifyKey("user_name", ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_36() {
    to_be(call("beautify_beautifyKey", &[s("user_name"), s("ol")]), s("user_name"), "beautifyKey › beautifyKey(\"user_name\", ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)");
}

/// isEqual › isEqual("name", name)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_26() {
    to_be(call("isEqual_isEqual", &[s("name"), s("name")]), V::Bool(true), "isEqual › isEqual(\"name\", name) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(0, 0)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_1() {
    to_be(call("isEqual_isEqual", &[n(0.0), n(0.0)]), V::Bool(true), "isEqual › isEqual(0, 0) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(0, 1)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_2() {
    to_be(call("isEqual_isEqual", &[n(0.0), n(1.0)]), V::Bool(false), "isEqual › isEqual(0, 1) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(false, false)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_3() {
    to_be(call("isEqual_isEqual", &[V::Bool(false), V::Bool(false)]), V::Bool(true), "isEqual › isEqual(false, false) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(false, true)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_4() {
    to_be(call("isEqual_isEqual", &[V::Bool(false), V::Bool(true)]), V::Bool(false), "isEqual › isEqual(false, true) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(true, true)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_5() {
    to_be(call("isEqual_isEqual", &[V::Bool(true), V::Bool(true)]), V::Bool(true), "isEqual › isEqual(true, true) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(true, false)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_6() {
    to_be(call("isEqual_isEqual", &[V::Bool(true), V::Bool(false)]), V::Bool(false), "isEqual › isEqual(true, false) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(null, null)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_7() {
    to_be(call("isEqual_isEqual", &[V::Null, V::Null]), V::Bool(true), "isEqual › isEqual(null, null) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(undefined, undefined)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_8() {
    to_be(call("isEqual_isEqual", &[undef(), undef()]), V::Bool(true), "isEqual › isEqual(undefined, undefined) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual("name", names)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_9() {
    to_be(call("isEqual_isEqual", &[s("name"), s("names")]), V::Bool(false), "isEqual › isEqual(\"name\", names) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual("0", 0)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_10() {
    to_be(call("isEqual_isEqual", &[s("0"), n(0.0)]), V::Bool(false), "isEqual › isEqual(\"0\", 0) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual(0, false)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_11() {
    to_be(call("isEqual_isEqual", &[n(0.0), V::Bool(false)]), V::Bool(false), "isEqual › isEqual(0, false) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual({"$port":"immutable.Map","args":[{"a":"name"}]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_12() {
    to_be(call("isEqual_isEqual", &[port("immutable.Map", &[obj(vec![("a", s("name"))])]), port("immutable.Map", &[obj(vec![("a", s("name"))])])]), V::Bool(true), "isEqual › isEqual({\"$port\":\"immutable.Map\",\"args\":[{\"a\":\"name\"}]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual({"$port":"immutable.Map","args":[{"a":"name1"}]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_13() {
    to_be(call("isEqual_isEqual", &[port("immutable.Map", &[obj(vec![("a", s("name1"))])]), port("immutable.Map", &[obj(vec![("a", s("name"))])])]), V::Bool(false), "isEqual › isEqual({\"$port\":\"immutable.Map\",\"args\":[{\"a\":\"name1\"}]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual({"$port":"immutable.List","args":[["name"]]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_14() {
    to_be(call("isEqual_isEqual", &[port("immutable.List", &[arr(vec![s("name")])]), port("immutable.List", &[arr(vec![s("name")])])]), V::Bool(true), "isEqual › isEqual({\"$port\":\"immutable.List\",\"args\":[[\"name\"]]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// isEqual › isEqual({"$port":"immutable.List","args":[["name1"]]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_15() {
    to_be(call("isEqual_isEqual", &[port("immutable.List", &[arr(vec![s("name1")])]), port("immutable.List", &[arr(vec![s("name")])])]), V::Bool(false), "isEqual › isEqual({\"$port\":\"immutable.List\",\"args\":[[\"name1\"]]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)");
}

/// keysToName › keysToName({"$port":"immutable.List","args":[[]]}, __root)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_42() {
    to_be(call("keysToName_keysToName", &[port("immutable.List", &[arr(vec![])])]), s("__root"), "keysToName › keysToName({\"$port\":\"immutable.List\",\"args\":[[]]}, __root) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// keysToName › keysToName({"$port":"immutable.List","args":[["profile"]]}, profile)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_1() {
    to_be(call("keysToName_keysToName", &[port("immutable.List", &[arr(vec![s("profile")])])]), s("profile"), "keysToName › keysToName({\"$port\":\"immutable.List\",\"args\":[[\"profile\"]]}, profile) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// keysToName › keysToName(["profile"], profile)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_2() {
    to_be(call("keysToName_keysToName", &[arr(vec![s("profile")])]), s("profile"), "keysToName › keysToName([\"profile\"], profile) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// keysToName › keysToName({"$port":"immutable.List","args":[["profile",0]]}, profile[0])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_3() {
    to_be(call("keysToName_keysToName", &[port("immutable.List", &[arr(vec![s("profile"), n(0.0)])])]), s("profile[0]"), "keysToName › keysToName({\"$port\":\"immutable.List\",\"args\":[[\"profile\",0]]}, profile[0]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// keysToName › keysToName(["profile",0], profile[0])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_4() {
    to_be(call("keysToName_keysToName", &[arr(vec![s("profile"), n(0.0)])]), s("profile[0]"), "keysToName › keysToName([\"profile\",0], profile[0]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// keysToName › keysToName(["profile","address","street"], profile[address][street])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_5() {
    to_be(call("keysToName_keysToName", &[arr(vec![s("profile"), s("address"), s("street")])]), s("profile[address][street]"), "keysToName › keysToName([\"profile\",\"address\",\"street\"], profile[address][street]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// keysToName › keysToName(["xz_[]"], xz_%5B%5D)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_6() {
    to_be(call("keysToName_keysToName", &[arr(vec![s("xz_[]")])]), s("xz_%5B%5D"), "keysToName › keysToName([\"xz_[]\"], xz_%5B%5D) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// keysToName › keysToName(["abc","xz_[]"], abc[xz_%5B%5D])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_7() {
    to_be(call("keysToName_keysToName", &[arr(vec![s("abc"), s("xz_[]")])]), s("abc[xz_%5B%5D]"), "keysToName › keysToName([\"abc\",\"xz_[]\"], abc[xz_%5B%5D]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)");
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_62() {
    to_be(call("schemaTypeIs_schemaTypeIs", &[s("null"), s("null")]), V::Bool(true), "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)");
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_1() {
    to_be(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("null"), s("string")]), s("null")]), V::Bool(true), "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)");
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_2() {
    to_be(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("null"), s("string")]), s("string")]), V::Bool(true), "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)");
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_3() {
    to_be(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("string")]), s("string")]), V::Bool(true), "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)");
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_4() {
    to_be(call("schemaTypeIs_schemaTypeIs", &[s("string"), s("string")]), V::Bool(true), "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)");
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_5() {
    to_be(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("string"), s("number")]), s("string")]), V::Bool(true), "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)");
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_6() {
    to_be(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("number")]), s("number")]), V::Bool(true), "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)");
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_99() {
    to_be(call("schemaTypeIs_schemaTypeIsNumeric", &[arr(vec![s("string")])]), V::Bool(false), "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)");
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_1() {
    to_be(call("schemaTypeIs_schemaTypeIsNumeric", &[s("string")]), V::Bool(false), "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)");
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_2() {
    to_be(call("schemaTypeIs_schemaTypeIsNumeric", &[arr(vec![s("string"), s("number")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)");
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_3() {
    to_be(call("schemaTypeIs_schemaTypeIsNumeric", &[arr(vec![s("number")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)");
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_4() {
    to_be(call("schemaTypeIs_schemaTypeIsNumeric", &[s("number")]), V::Bool(true), "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)");
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_5() {
    to_be(call("schemaTypeIs_schemaTypeIsNumeric", &[s("integer")]), V::Bool(true), "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_173() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[s("string"), arr(vec![s("string"), s("number")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_1() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[s("number"), arr(vec![s("string"), s("number")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_2() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[s("integer"), arr(vec![s("string"), s("number")])]), V::Bool(false), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_3() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("number")]), arr(vec![s("string")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_4() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("number")]), arr(vec![s("integer")])]), V::Bool(false), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_5() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("number")]), arr(vec![s("string"), s("integer")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_6() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("array")]), arr(vec![s("string"), s("integer")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_7() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[s("boolean"), arr(vec![s("string"), s("number")])]), V::Bool(false), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_8() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[port("immutable.List", &[arr(vec![s("string"), s("array")])]), arr(vec![s("string"), s("integer")])]), V::Bool(true), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_9() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[port("immutable.List", &[arr(vec![s("string"), s("array")])]), arr(vec![s("integer")])]), V::Bool(false), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_10() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[undef(), arr(vec![s("string"), s("number")])]), V::Bool(false), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_11() {
    to_be(call("schemaTypeIs_schemaTypeIsAny", &[V::Null, arr(vec![s("string"), s("number")])]), V::Bool(false), "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_85() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[s("null"), s("null"), undef()]), V::Bool(true), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_1() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("null"), s("string")]), s("null"), undef()]), V::Bool(false), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_2() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("null"), s("string")]), s("string"), undef()]), V::Bool(true), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_3() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("null"), s("string")]), s("string"), V::Null]), V::Bool(false), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_4() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("string")]), s("string"), undef()]), V::Bool(true), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_5() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[port("immutable.List", &[arr(vec![s("string")])]), s("string"), undef()]), V::Bool(true), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_6() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[s("string"), s("string"), undef()]), V::Bool(true), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_7() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("string"), s("number")]), s("string"), undef()]), V::Bool(false), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_8() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[port("immutable.List", &[arr(vec![s("string"), s("number")])]), s("string"), undef()]), V::Bool(false), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_9() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![]), s("string"), undef()]), V::Bool(false), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_10() {
    to_be(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[V::Null, s("string"), undef()]), V::Bool(false), "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_83() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[V::Null]), undef(), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_1() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[undef()]), undef(), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_2() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[n(123.0)]), undef(), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_3() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[s("abc")]), s("abc"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_4() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[s("string")]), s("string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_5() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("null")])]), s("null"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_6() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("string")])]), s("string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_7() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("null"), s("string")])]), s("string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_8() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("string"), s("number")])]), s("number+string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_9() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("number"), s("string")])]), s("number+string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_10() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("null"), s("string"), s("number"), s("boolean")])]), s("boolean+number+string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_11() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[port("immutable.List", &[arr(vec![s("number")])])]), s("number"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_12() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[port("immutable.List", &[arr(vec![s("number"), s("string")])])]), s("number+string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_13() {
    to_be(call("schemaTypeToDistinct_schemaTypeToDistinct", &[port("immutable.List", &[arr(vec![s("null"), s("string")])])]), s("string"), "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)");
}
