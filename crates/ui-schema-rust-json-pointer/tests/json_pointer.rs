//! The unit tests of `@ui-schema/json-pointer` that call one export and check its answer, translated to Rust.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
mod support;
use support::*;

/// JSONPointer › escapePointer("~"): "~0"
/// (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)
#[test]
fn escape_pointer__escapepointer_escapepointer_line_12() {
    to_be(call("escapePointer_escapePointer", &[s("~")]), s("~0"), "JSONPointer › escapePointer(\"~\"): \"~0\" (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)");
}

/// JSONPointer › escapePointer("/"): "~1"
/// (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)
#[test]
fn escape_pointer__escapepointer_escapepointer_line_1() {
    to_be(call("escapePointer_escapePointer", &[s("/")]), s("~1"), "JSONPointer › escapePointer(\"/\"): \"~1\" (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)");
}

/// JSONPointer › escapePointer("d/a~b/c~"): "d~1a~0b~1c~0"
/// (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)
#[test]
fn escape_pointer__escapepointer_escapepointer_line_2() {
    to_be(call("escapePointer_escapePointer", &[s("d/a~b/c~")]), s("d~1a~0b~1c~0"), "JSONPointer › escapePointer(\"d/a~b/c~\"): \"d~1a~0b~1c~0\" (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_11() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/bar~0/baz~1/%a")]), "equals", &[port("immutable.List", &[arr(vec![s("foo"), s("bar~"), s("baz/"), s("%a")])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_1() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("")]), "equals", &[port("immutable.List", &[arr(vec![])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_2() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/foo")]), "equals", &[port("immutable.List", &[arr(vec![s("foo")])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_3() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/0")]), "equals", &[port("immutable.List", &[arr(vec![s("foo"), s("0")])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_4() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/")]), "equals", &[port("immutable.List", &[arr(vec![])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_5() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/i\\j")]), "equals", &[port("immutable.List", &[arr(vec![s("i\\j")])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_6() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/ ")]), "equals", &[port("immutable.List", &[arr(vec![s(" ")])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_7() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/-/bar")]), "equals", &[port("immutable.List", &[arr(vec![s("foo"), s("-"), s("bar")])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_8() {
    to_be(through(call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/1.0")]), "equals", &[port("immutable.List", &[arr(vec![s("foo"), s("1.0")])])]), V::Bool(true), "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/bar~0/baz~1/%a","keys":["foo","bar~","baz/","%a"],"data":{"foo":{"bar~":{"baz/":{"%a":"value"}}}},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_10() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/bar~0/baz~1/%a"), port("immutable.fromJS", &[obj(vec![("foo", obj(vec![("bar~", obj(vec![("baz/", obj(vec![("%a", s("value"))]))]))]))])])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/bar~0/baz~1/%a\",\"keys\":[\"foo\",\"bar~\",\"baz/\",\"%a\"],\"data\":{\"foo\":{\"bar~\":{\"baz/\":{\"%a\":\"value\"}}}},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"","keys":[],"data":"value","value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_1() {
    to_be(call("resolvePointer_resolvePointer", &[s(""), port("immutable.fromJS", &[s("value")])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"\",\"keys\":[],\"data\":\"value\",\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo","keys":["foo"],"data":{"foo":"value"},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_2() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo"), port("immutable.fromJS", &[obj(vec![("foo", s("value"))])])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo\",\"keys\":[\"foo\"],\"data\":{\"foo\":\"value\"},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/0","keys":["foo","0"],"data":{"foo":["bar","baz"]},"value":"bar"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_3() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/0"), port("immutable.fromJS", &[obj(vec![("foo", arr(vec![s("bar"), s("baz")]))])])]), s("bar"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/0\",\"keys\":[\"foo\",\"0\"],\"data\":{\"foo\":[\"bar\",\"baz\"]},\"value\":\"bar\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/","keys":[],"data":"bar","value":"bar"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_4() {
    to_be(call("resolvePointer_resolvePointer", &[s("/"), port("immutable.fromJS", &[s("bar")])]), s("bar"), "JSONPointer › resolvePointer() {\"pointer\":\"/\",\"keys\":[],\"data\":\"bar\",\"value\":\"bar\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/i\\j","keys":["i\\j"],"data":{"i\\j":"value"},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_5() {
    to_be(call("resolvePointer_resolvePointer", &[s("/i\\j"), port("immutable.fromJS", &[obj(vec![("i\\j", s("value"))])])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/i\\\\j\",\"keys\":[\"i\\\\j\"],\"data\":{\"i\\\\j\":\"value\"},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/ ","keys":[" "],"data":{" ":"value"},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_6() {
    to_be(call("resolvePointer_resolvePointer", &[s("/ "), port("immutable.fromJS", &[obj(vec![(" ", s("value"))])])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/ \",\"keys\":[\" \"],\"data\":{\" \":\"value\"},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/-/bar","keys":["foo","-","bar"],"data":{"foo":{"-":{"bar":"a","baz":"b"}}},"value":"a"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_7() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/-/bar"), port("immutable.fromJS", &[obj(vec![("foo", obj(vec![("-", obj(vec![("bar", s("a")), ("baz", s("b"))]))]))])])]), s("a"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/-/bar\",\"keys\":[\"foo\",\"-\",\"bar\"],\"data\":{\"foo\":{\"-\":{\"bar\":\"a\",\"baz\":\"b\"}}},\"value\":\"a\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/1.0","keys":["foo","1.0"],"data":{"foo":{"1.0":"var"}},"value":"var"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_8() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/1.0"), port("immutable.fromJS", &[obj(vec![("foo", obj(vec![("1.0", s("var"))]))])])]), s("var"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/1.0\",\"keys\":[\"foo\",\"1.0\"],\"data\":{\"foo\":{\"1.0\":\"var\"}},\"value\":\"var\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/bar~0/baz~1/%a","keys":["foo","bar~","baz/","%a"],"data":{"foo":{"bar~":{"baz/":{"%a":"value"}}}},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_19() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/bar~0/baz~1/%a"), obj(vec![("foo", obj(vec![("bar~", obj(vec![("baz/", obj(vec![("%a", s("value"))]))]))]))])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/bar~0/baz~1/%a\",\"keys\":[\"foo\",\"bar~\",\"baz/\",\"%a\"],\"data\":{\"foo\":{\"bar~\":{\"baz/\":{\"%a\":\"value\"}}}},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"","keys":[],"data":"value","value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_9() {
    to_be(call("resolvePointer_resolvePointer", &[s(""), s("value")]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"\",\"keys\":[],\"data\":\"value\",\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo","keys":["foo"],"data":{"foo":"value"},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_11() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo"), obj(vec![("foo", s("value"))])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo\",\"keys\":[\"foo\"],\"data\":{\"foo\":\"value\"},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/0","keys":["foo","0"],"data":{"foo":["bar","baz"]},"value":"bar"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_12() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/0"), obj(vec![("foo", arr(vec![s("bar"), s("baz")]))])]), s("bar"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/0\",\"keys\":[\"foo\",\"0\"],\"data\":{\"foo\":[\"bar\",\"baz\"]},\"value\":\"bar\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/","keys":[],"data":"bar","value":"bar"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_13() {
    to_be(call("resolvePointer_resolvePointer", &[s("/"), s("bar")]), s("bar"), "JSONPointer › resolvePointer() {\"pointer\":\"/\",\"keys\":[],\"data\":\"bar\",\"value\":\"bar\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/i\\j","keys":["i\\j"],"data":{"i\\j":"value"},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_14() {
    to_be(call("resolvePointer_resolvePointer", &[s("/i\\j"), obj(vec![("i\\j", s("value"))])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/i\\\\j\",\"keys\":[\"i\\\\j\"],\"data\":{\"i\\\\j\":\"value\"},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/ ","keys":[" "],"data":{" ":"value"},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_15() {
    to_be(call("resolvePointer_resolvePointer", &[s("/ "), obj(vec![(" ", s("value"))])]), s("value"), "JSONPointer › resolvePointer() {\"pointer\":\"/ \",\"keys\":[\" \"],\"data\":{\" \":\"value\"},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/-/bar","keys":["foo","-","bar"],"data":{"foo":{"-":{"bar":"a","baz":"b"}}},"value":"a"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_16() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/-/bar"), obj(vec![("foo", obj(vec![("-", obj(vec![("bar", s("a")), ("baz", s("b"))]))]))])]), s("a"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/-/bar\",\"keys\":[\"foo\",\"-\",\"bar\"],\"data\":{\"foo\":{\"-\":{\"bar\":\"a\",\"baz\":\"b\"}}},\"value\":\"a\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/1.0","keys":["foo","1.0"],"data":{"foo":{"1.0":"var"}},"value":"var"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_17() {
    to_be(call("resolvePointer_resolvePointer", &[s("/foo/1.0"), obj(vec![("foo", obj(vec![("1.0", s("var"))]))])]), s("var"), "JSONPointer › resolvePointer() {\"pointer\":\"/foo/1.0\",\"keys\":[\"foo\",\"1.0\"],\"data\":{\"foo\":{\"1.0\":\"var\"}},\"value\":\"var\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)");
}

/// JSONPointer › resolvePointer() {"pointer":"/arr/length","data":{"arr":[1,2]},"value":{"$u":1}} (not existing)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_44() {
    to_be(call("resolvePointer_resolvePointer", &[s("/arr/length"), obj(vec![("arr", arr(vec![n(1.0), n(2.0)]))])]), undef(), "JSONPointer › resolvePointer() {\"pointer\":\"/arr/length\",\"data\":{\"arr\":[1,2]},\"value\":{\"$u\":1}} (not existing) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)");
}

/// JSONPointer › resolvePointer() {"pointer":"/arr/length","data":{"arr":{"$port":"immutable.List","args":[[1,2]]}},"value":{"$u":1}} (not existing)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_18() {
    to_be(call("resolvePointer_resolvePointer", &[s("/arr/length"), obj(vec![("arr", port("immutable.List", &[arr(vec![n(1.0), n(2.0)])]))])]), undef(), "JSONPointer › resolvePointer() {\"pointer\":\"/arr/length\",\"data\":{\"arr\":{\"$port\":\"immutable.List\",\"args\":[[1,2]]}},\"value\":{\"$u\":1}} (not existing) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)");
}

/// JSONPointer › resolvePointer() {"pointer":"/obj/none","data":{"obj":null},"value":{"$u":1}} (not existing)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_20() {
    to_be(call("resolvePointer_resolvePointer", &[s("/obj/none"), obj(vec![("obj", V::Null)])]), undef(), "JSONPointer › resolvePointer() {\"pointer\":\"/obj/none\",\"data\":{\"obj\":null},\"value\":{\"$u\":1}} (not existing) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_10() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s("foo"), s("bar~"), s("baz/"), s("%a")])])]), s("/foo/bar~0/baz~1/%a"), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_1() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![])])]), s(""), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_2() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s("foo")])])]), s("/foo"), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_3() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s("foo"), s("0")])])]), s("/foo/0"), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_4() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s("i\\j")])])]), s("/i\\j"), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_5() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s(" ")])])]), s("/ "), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_6() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s("foo"), s("-"), s("bar")])])]), s("/foo/-/bar"), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_7() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s("foo"), s("1.0")])])]), s("/foo/1.0"), "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_17() {
    to_be(call("toPointer_toPointer", &[arr(vec![s("foo"), s("bar~"), s("baz/"), s("%a")])]), s("/foo/bar~0/baz~1/%a"), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_8() {
    to_be(call("toPointer_toPointer", &[arr(vec![])]), s(""), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_9() {
    to_be(call("toPointer_toPointer", &[arr(vec![s("foo")])]), s("/foo"), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_11() {
    to_be(call("toPointer_toPointer", &[arr(vec![s("foo"), s("0")])]), s("/foo/0"), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_12() {
    to_be(call("toPointer_toPointer", &[arr(vec![s("i\\j")])]), s("/i\\j"), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_13() {
    to_be(call("toPointer_toPointer", &[arr(vec![s(" ")])]), s("/ "), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_14() {
    to_be(call("toPointer_toPointer", &[arr(vec![s("foo"), s("-"), s("bar")])]), s("/foo/-/bar"), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_15() {
    to_be(call("toPointer_toPointer", &[arr(vec![s("foo"), s("1.0")])]), s("/foo/1.0"), "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)");
}

/// toPointer › toPointer($keys): $pointer (with numbers)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:33)
#[test]
fn to_pointer__topointer_topointer_line_33() {
    to_be(call("toPointer_toPointer", &[arr(vec![s("oneOf"), n(0.0)])]), s("/oneOf/0"), "toPointer › toPointer($keys): $pointer (with numbers) (packages/json-pointer/src/toPointer/toPointer.test.ts:33)");
}

/// toPointer › toPointer($keys): $pointer (with numbers)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:33)
#[test]
fn to_pointer__topointer_topointer_line_16() {
    to_be(call("toPointer_toPointer", &[port("immutable.List", &[arr(vec![s("oneOf"), n(0.0)])])]), s("/oneOf/0"), "toPointer › toPointer($keys): $pointer (with numbers) (packages/json-pointer/src/toPointer/toPointer.test.ts:33)");
}

/// JSONPointer › unescapePointer("~0"): "~"
/// (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)
#[test]
fn unescape_pointer__unescapepointer_unescapepointer_line_12() {
    to_be(call("unescapePointer_unescapePointer", &[s("~0")]), s("~"), "JSONPointer › unescapePointer(\"~0\"): \"~\" (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)");
}

/// JSONPointer › unescapePointer("~1"): "/"
/// (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)
#[test]
fn unescape_pointer__unescapepointer_unescapepointer_line_1() {
    to_be(call("unescapePointer_unescapePointer", &[s("~1")]), s("/"), "JSONPointer › unescapePointer(\"~1\"): \"/\" (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)");
}

/// JSONPointer › unescapePointer("d~1a~0b~1c~0"): "d/a~b/c~"
/// (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)
#[test]
fn unescape_pointer__unescapepointer_unescapepointer_line_2() {
    to_be(call("unescapePointer_unescapePointer", &[s("d~1a~0b~1c~0")]), s("d/a~b/c~"), "JSONPointer › unescapePointer(\"d~1a~0b~1c~0\"): \"d/a~b/c~\" (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)");
}
