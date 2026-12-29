//! The unit tests of `@ui-schema/json-pointer`, translated to Rust: each assertion of the original's test files, with the test's
//! own steps before it, checks the same values with the same matcher.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
#![allow(unused_variables, unused_mut, unused_parens, unused_braces, unreachable_code, clippy::all)]
mod support;
use support::*;

/// JSONPointer › escapePointer("~"): "~0"
/// (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)
#[test]
fn escape_pointer__escapepointer_escapepointer_line_12() {
    let test = "JSONPointer › escapePointer(\"~\"): \"~0\" (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("escapePointer_escapePointer", &[s("~")])?) })();
        expect("toBe", got, Some(s("~0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › escapePointer("/"): "~1"
/// (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)
#[test]
fn escape_pointer__escapepointer_escapepointer_line_1() {
    let test = "JSONPointer › escapePointer(\"/\"): \"~1\" (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("escapePointer_escapePointer", &[s("/")])?) })();
        expect("toBe", got, Some(s("~1")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › escapePointer("d/a~b/c~"): "d~1a~0b~1c~0"
/// (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)
#[test]
fn escape_pointer__escapepointer_escapepointer_line_2() {
    let test = "JSONPointer › escapePointer(\"d/a~b/c~\"): \"d~1a~0b~1c~0\" (packages/json-pointer/src/escapePointer/escapePointer.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("escapePointer_escapePointer", &[s("d/a~b/c~")])?) })();
        expect("toBe", got, Some(s("d~1a~0b~1c~0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_11() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/bar~0/baz~1/%a")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![s("foo"), s("bar~"), s("baz/"), s("%a")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_1() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_2() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/foo")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![s("foo")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_3() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/0")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![s("foo"), s("0")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_4() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_5() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/i\\j")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![s("i\\j")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_6() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/ ")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![s(" ")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_7() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/-/bar")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![s("foo"), s("-"), s("bar")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › pointerToKeySeq($keys) $pointer
/// (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)
#[test]
fn pointer_to_key_seq__pointertokeyseq_pointertokeyseq_line_8() {
    let test = "JSONPointer › pointerToKeySeq($keys) $pointer (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.test.ts:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_keySeq: V = call("pointerToKeySeq_pointerToKeySeq", &[s("/foo/1.0")])?;
        let got: R = (|| -> R { Ok(method_of(&l_keySeq.clone(), "equals", &[port_call("immutable.List", &[arr(vec![s("foo"), s("1.0")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/bar~0/baz~1/%a","keys":["foo","bar~","baz/","%a"],"data":{"foo":{"bar~":{"baz/":{"%a":"value"}}}},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_10() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/bar~0/baz~1/%a\",\"keys\":[\"foo\",\"bar~\",\"baz/\",\"%a\"],\"data\":{\"foo\":{\"bar~\":{\"baz/\":{\"%a\":\"value\"}}}},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/bar~0/baz~1/%a"), port_call("immutable.fromJS", &[obj(vec![("foo", obj(vec![("bar~", obj(vec![("baz/", obj(vec![("%a", s("value"))]))]))]))])])?])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"","keys":[],"data":"value","value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_1() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"\",\"keys\":[],\"data\":\"value\",\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s(""), port_call("immutable.fromJS", &[s("value")])?])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo","keys":["foo"],"data":{"foo":"value"},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_2() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo\",\"keys\":[\"foo\"],\"data\":{\"foo\":\"value\"},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo"), port_call("immutable.fromJS", &[obj(vec![("foo", s("value"))])])?])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/0","keys":["foo","0"],"data":{"foo":["bar","baz"]},"value":"bar"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_3() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/0\",\"keys\":[\"foo\",\"0\"],\"data\":{\"foo\":[\"bar\",\"baz\"]},\"value\":\"bar\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/0"), port_call("immutable.fromJS", &[obj(vec![("foo", arr(vec![s("bar"), s("baz")]))])])?])?) })();
        expect("toBe", got, Some(s("bar")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/","keys":[],"data":"bar","value":"bar"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_4() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/\",\"keys\":[],\"data\":\"bar\",\"value\":\"bar\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/"), port_call("immutable.fromJS", &[s("bar")])?])?) })();
        expect("toBe", got, Some(s("bar")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/i\\j","keys":["i\\j"],"data":{"i\\j":"value"},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_5() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/i\\\\j\",\"keys\":[\"i\\\\j\"],\"data\":{\"i\\\\j\":\"value\"},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/i\\j"), port_call("immutable.fromJS", &[obj(vec![("i\\j", s("value"))])])?])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/ ","keys":[" "],"data":{" ":"value"},"value":"value"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_6() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/ \",\"keys\":[\" \"],\"data\":{\" \":\"value\"},\"value\":\"value\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/ "), port_call("immutable.fromJS", &[obj(vec![(" ", s("value"))])])?])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/-/bar","keys":["foo","-","bar"],"data":{"foo":{"-":{"bar":"a","baz":"b"}}},"value":"a"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_7() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/-/bar\",\"keys\":[\"foo\",\"-\",\"bar\"],\"data\":{\"foo\":{\"-\":{\"bar\":\"a\",\"baz\":\"b\"}}},\"value\":\"a\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/-/bar"), port_call("immutable.fromJS", &[obj(vec![("foo", obj(vec![("-", obj(vec![("bar", s("a")), ("baz", s("b"))]))]))])])?])?) })();
        expect("toBe", got, Some(s("a")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/1.0","keys":["foo","1.0"],"data":{"foo":{"1.0":"var"}},"value":"var"} (immutable)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_8() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/1.0\",\"keys\":[\"foo\",\"1.0\"],\"data\":{\"foo\":{\"1.0\":\"var\"}},\"value\":\"var\"} (immutable) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/1.0"), port_call("immutable.fromJS", &[obj(vec![("foo", obj(vec![("1.0", s("var"))]))])])?])?) })();
        expect("toBe", got, Some(s("var")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/bar~0/baz~1/%a","keys":["foo","bar~","baz/","%a"],"data":{"foo":{"bar~":{"baz/":{"%a":"value"}}}},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_19() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/bar~0/baz~1/%a\",\"keys\":[\"foo\",\"bar~\",\"baz/\",\"%a\"],\"data\":{\"foo\":{\"bar~\":{\"baz/\":{\"%a\":\"value\"}}}},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/bar~0/baz~1/%a"), obj(vec![("foo", obj(vec![("bar~", obj(vec![("baz/", obj(vec![("%a", s("value"))]))]))]))])])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"","keys":[],"data":"value","value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_9() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"\",\"keys\":[],\"data\":\"value\",\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s(""), s("value")])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo","keys":["foo"],"data":{"foo":"value"},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_11() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo\",\"keys\":[\"foo\"],\"data\":{\"foo\":\"value\"},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo"), obj(vec![("foo", s("value"))])])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/0","keys":["foo","0"],"data":{"foo":["bar","baz"]},"value":"bar"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_12() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/0\",\"keys\":[\"foo\",\"0\"],\"data\":{\"foo\":[\"bar\",\"baz\"]},\"value\":\"bar\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/0"), obj(vec![("foo", arr(vec![s("bar"), s("baz")]))])])?) })();
        expect("toBe", got, Some(s("bar")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/","keys":[],"data":"bar","value":"bar"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_13() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/\",\"keys\":[],\"data\":\"bar\",\"value\":\"bar\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/"), s("bar")])?) })();
        expect("toBe", got, Some(s("bar")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/i\\j","keys":["i\\j"],"data":{"i\\j":"value"},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_14() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/i\\\\j\",\"keys\":[\"i\\\\j\"],\"data\":{\"i\\\\j\":\"value\"},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/i\\j"), obj(vec![("i\\j", s("value"))])])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/ ","keys":[" "],"data":{" ":"value"},"value":"value"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_15() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/ \",\"keys\":[\" \"],\"data\":{\" \":\"value\"},\"value\":\"value\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/ "), obj(vec![(" ", s("value"))])])?) })();
        expect("toBe", got, Some(s("value")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/-/bar","keys":["foo","-","bar"],"data":{"foo":{"-":{"bar":"a","baz":"b"}}},"value":"a"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_16() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/-/bar\",\"keys\":[\"foo\",\"-\",\"bar\"],\"data\":{\"foo\":{\"-\":{\"bar\":\"a\",\"baz\":\"b\"}}},\"value\":\"a\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/-/bar"), obj(vec![("foo", obj(vec![("-", obj(vec![("bar", s("a")), ("baz", s("b"))]))]))])])?) })();
        expect("toBe", got, Some(s("a")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/foo/1.0","keys":["foo","1.0"],"data":{"foo":{"1.0":"var"}},"value":"var"} (native-JS)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_17() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/foo/1.0\",\"keys\":[\"foo\",\"1.0\"],\"data\":{\"foo\":{\"1.0\":\"var\"}},\"value\":\"var\"} (native-JS) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/foo/1.0"), obj(vec![("foo", obj(vec![("1.0", s("var"))]))])])?) })();
        expect("toBe", got, Some(s("var")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/arr/length","data":{"arr":[1,2]},"value":{"$u":1}} (not existing)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_44() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/arr/length\",\"data\":{\"arr\":[1,2]},\"value\":{\"$u\":1}} (not existing) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/arr/length"), obj(vec![("arr", arr(vec![n(1.0), n(2.0)]))])])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/arr/length","data":{"arr":{"$port":"immutable.List","args":[[1,2]]}},"value":{"$u":1}} (not existing)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_18() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/arr/length\",\"data\":{\"arr\":{\"$port\":\"immutable.List\",\"args\":[[1,2]]}},\"value\":{\"$u\":1}} (not existing) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/arr/length"), obj(vec![("arr", port_call("immutable.List", &[arr(vec![n(1.0), n(2.0)])])?)])])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › resolvePointer() {"pointer":"/obj/none","data":{"obj":null},"value":{"$u":1}} (not existing)
/// (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)
#[test]
fn resolve_pointer__resolvepointer_resolvepointer_line_20() {
    let test = "JSONPointer › resolvePointer() {\"pointer\":\"/obj/none\",\"data\":{\"obj\":null},\"value\":{\"$u\":1}} (not existing) (packages/json-pointer/src/resolvePointer/resolvePointer.test.ts:44)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("resolvePointer_resolvePointer", &[s("/obj/none"), obj(vec![("obj", V::Null)])])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_10() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s("foo"), s("bar~"), s("baz/"), s("%a")])])?])?) })();
        expect("toBe", got, Some(s("/foo/bar~0/baz~1/%a")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_1() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![])])?])?) })();
        expect("toBe", got, Some(s("")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_2() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s("foo")])])?])?) })();
        expect("toBe", got, Some(s("/foo")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_3() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s("foo"), s("0")])])?])?) })();
        expect("toBe", got, Some(s("/foo/0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_4() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s("i\\j")])])?])?) })();
        expect("toBe", got, Some(s("/i\\j")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_5() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s(" ")])])?])?) })();
        expect("toBe", got, Some(s("/ ")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_6() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s("foo"), s("-"), s("bar")])])?])?) })();
        expect("toBe", got, Some(s("/foo/-/bar")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (immutable)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:10)
#[test]
fn to_pointer__topointer_topointer_line_7() {
    let test = "toPointer › toPointer($keys): $pointer (immutable) (packages/json-pointer/src/toPointer/toPointer.test.ts:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s("foo"), s("1.0")])])?])?) })();
        expect("toBe", got, Some(s("/foo/1.0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_17() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s("foo"), s("bar~"), s("baz/"), s("%a")])])?) })();
        expect("toBe", got, Some(s("/foo/bar~0/baz~1/%a")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_8() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![])])?) })();
        expect("toBe", got, Some(s("")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_9() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s("foo")])])?) })();
        expect("toBe", got, Some(s("/foo")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_11() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s("foo"), s("0")])])?) })();
        expect("toBe", got, Some(s("/foo/0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_12() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s("i\\j")])])?) })();
        expect("toBe", got, Some(s("/i\\j")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_13() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s(" ")])])?) })();
        expect("toBe", got, Some(s("/ ")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_14() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s("foo"), s("-"), s("bar")])])?) })();
        expect("toBe", got, Some(s("/foo/-/bar")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (native-JS)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:17)
#[test]
fn to_pointer__topointer_topointer_line_15() {
    let test = "toPointer › toPointer($keys): $pointer (native-JS) (packages/json-pointer/src/toPointer/toPointer.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s("foo"), s("1.0")])])?) })();
        expect("toBe", got, Some(s("/foo/1.0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (with numbers)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:33)
#[test]
fn to_pointer__topointer_topointer_line_33() {
    let test = "toPointer › toPointer($keys): $pointer (with numbers) (packages/json-pointer/src/toPointer/toPointer.test.ts:33)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[arr(vec![s("oneOf"), n(0.0)])])?) })();
        expect("toBe", got, Some(s("/oneOf/0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// toPointer › toPointer($keys): $pointer (with numbers)
/// (packages/json-pointer/src/toPointer/toPointer.test.ts:33)
#[test]
fn to_pointer__topointer_topointer_line_16() {
    let test = "toPointer › toPointer($keys): $pointer (with numbers) (packages/json-pointer/src/toPointer/toPointer.test.ts:33)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("toPointer_toPointer", &[port_call("immutable.List", &[arr(vec![s("oneOf"), n(0.0)])])?])?) })();
        expect("toBe", got, Some(s("/oneOf/0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › unescapePointer("~0"): "~"
/// (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)
#[test]
fn unescape_pointer__unescapepointer_unescapepointer_line_12() {
    let test = "JSONPointer › unescapePointer(\"~0\"): \"~\" (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("unescapePointer_unescapePointer", &[s("~0")])?) })();
        expect("toBe", got, Some(s("~")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › unescapePointer("~1"): "/"
/// (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)
#[test]
fn unescape_pointer__unescapepointer_unescapepointer_line_1() {
    let test = "JSONPointer › unescapePointer(\"~1\"): \"/\" (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("unescapePointer_unescapePointer", &[s("~1")])?) })();
        expect("toBe", got, Some(s("/")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › unescapePointer("d~1a~0b~1c~0"): "d/a~b/c~"
/// (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)
#[test]
fn unescape_pointer__unescapepointer_unescapepointer_line_2() {
    let test = "JSONPointer › unescapePointer(\"d~1a~0b~1c~0\"): \"d/a~b/c~\" (packages/json-pointer/src/unescapePointer/unescapePointer.test.ts:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("unescapePointer_unescapePointer", &[s("d~1a~0b~1c~0")])?) })();
        expect("toBe", got, Some(s("d/a~b/c~")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › walkPointer() {"pointer":"/arr/1","data":{"arr":["a","b"]},"value":"b","pick":{"$fn":"pick","at":"packages/json-pointer/src/walkPointer/walkPointer.test.ts:4","source":"function pick(current: unknown, key: string | number) {\n if (Array.isArray(current)) {\n const index = Number(key)\n if (Number.isNaN(index)) {\n return undefined\n }\n return current[index]\n } else if (typeof current === 'object' && current) {\n return current[key]\n }\n return undefined\n}","term":{"lambda":["current","key"],"body":{"op":"?:","args":[{"port":"js.Array.isArray","args":[{"local":"current"}]},{"bind":"index","be":{"port":"js.Number","args":[{"local":"key"}]},"in":{"op":"?:","args":[{"port":"js.Number.isNaN","args":[{"local":"index"}]},{"v":{"$u":1}},{"get":{"local":"current"},"key":{"local":"index"}}]}},{"op":"?:","args":[{"op":"&&","args":[{"op":"===","args":[{"op":"typeof","args":[{"local":"current"}]},{"v":"object"}]},{"local":"current"}]},{"get":{"local":"current"},"key":{"local":"key"}},{"v":{"$u":1}}]}]}}}}
/// (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)
#[test]
fn walk_pointer__walkpointer_walkpointer_line_67() {
    let test = "JSONPointer › walkPointer() {\"pointer\":\"/arr/1\",\"data\":{\"arr\":[\"a\",\"b\"]},\"value\":\"b\",\"pick\":{\"$fn\":\"pick\",\"at\":\"packages/json-pointer/src/walkPointer/walkPointer.test.ts:4\",\"source\":\"function pick(current: unknown, key: string | number) {\\n    if (Array.isArray(current)) {\\n        const index = Number(key)\\n        if (Number.isNaN(index)) {\\n            return undefined\\n        }\\n        return current[index]\\n    } else if (typeof current === 'object' && current) {\\n        return current[key]\\n    }\\n    return undefined\\n}\",\"term\":{\"lambda\":[\"current\",\"key\"],\"body\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Array.isArray\",\"args\":[{\"local\":\"current\"}]},{\"bind\":\"index\",\"be\":{\"port\":\"js.Number\",\"args\":[{\"local\":\"key\"}]},\"in\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Number.isNaN\",\"args\":[{\"local\":\"index\"}]},{\"v\":{\"$u\":1}},{\"get\":{\"local\":\"current\"},\"key\":{\"local\":\"index\"}}]}},{\"op\":\"?:\",\"args\":[{\"op\":\"&&\",\"args\":[{\"op\":\"===\",\"args\":[{\"op\":\"typeof\",\"args\":[{\"local\":\"current\"}]},{\"v\":\"object\"}]},{\"local\":\"current\"}]},{\"get\":{\"local\":\"current\"},\"key\":{\"local\":\"key\"}},{\"v\":{\"$u\":1}}]}]}}}} (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("walkPointer_walkPointer", &[s("/arr/1"), obj(vec![("arr", arr(vec![s("a"), s("b")]))]), { lambda(move |args: &[V]| -> R { let l_current: V = arg(args, 0); let l_key: V = arg(args, 1); Ok((if rt::truthy(&port_call("js.Array.isArray", &[l_current.clone()])?) { { let l_index: V = port_call("js.Number", &[l_key.clone()])?; (if rt::truthy(&port_call("js.Number.isNaN", &[l_index.clone()])?) { V::Undef } else { get_key(&l_current.clone(), &l_index.clone(), false)? }) } } else { (if rt::truthy(&{ let t = op("===", &[op("typeof", &[l_current.clone()])?, s("object")])?; if rt::truthy(&t) { l_current.clone() } else { t } }) { get_key(&l_current.clone(), &l_key.clone(), false)? } else { V::Undef }) })) }) }])?) })();
        expect("toBe", got, Some(s("b")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › walkPointer() {"pointer":"/obj/person/name","data":{"obj":{"person":{"name":"Jane"}}},"value":"Jane","pick":{"$fn":"pick","at":"packages/json-pointer/src/walkPointer/walkPointer.test.ts:4","source":"function pick(current: unknown, key: string | number) {\n if (Array.isArray(current)) {\n const index = Number(key)\n if (Number.isNaN(index)) {\n return undefined\n }\n return current[index]\n } else if (typeof current === 'object' && current) {\n return current[key]\n }\n return undefined\n}","term":{"lambda":["current","key"],"body":{"op":"?:","args":[{"port":"js.Array.isArray","args":[{"local":"current"}]},{"bind":"index","be":{"port":"js.Number","args":[{"local":"key"}]},"in":{"op":"?:","args":[{"port":"js.Number.isNaN","args":[{"local":"index"}]},{"v":{"$u":1}},{"get":{"local":"current"},"key":{"local":"index"}}]}},{"op":"?:","args":[{"op":"&&","args":[{"op":"===","args":[{"op":"typeof","args":[{"local":"current"}]},{"v":"object"}]},{"local":"current"}]},{"get":{"local":"current"},"key":{"local":"key"}},{"v":{"$u":1}}]}]}}}}
/// (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)
#[test]
fn walk_pointer__walkpointer_walkpointer_line_1() {
    let test = "JSONPointer › walkPointer() {\"pointer\":\"/obj/person/name\",\"data\":{\"obj\":{\"person\":{\"name\":\"Jane\"}}},\"value\":\"Jane\",\"pick\":{\"$fn\":\"pick\",\"at\":\"packages/json-pointer/src/walkPointer/walkPointer.test.ts:4\",\"source\":\"function pick(current: unknown, key: string | number) {\\n    if (Array.isArray(current)) {\\n        const index = Number(key)\\n        if (Number.isNaN(index)) {\\n            return undefined\\n        }\\n        return current[index]\\n    } else if (typeof current === 'object' && current) {\\n        return current[key]\\n    }\\n    return undefined\\n}\",\"term\":{\"lambda\":[\"current\",\"key\"],\"body\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Array.isArray\",\"args\":[{\"local\":\"current\"}]},{\"bind\":\"index\",\"be\":{\"port\":\"js.Number\",\"args\":[{\"local\":\"key\"}]},\"in\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Number.isNaN\",\"args\":[{\"local\":\"index\"}]},{\"v\":{\"$u\":1}},{\"get\":{\"local\":\"current\"},\"key\":{\"local\":\"index\"}}]}},{\"op\":\"?:\",\"args\":[{\"op\":\"&&\",\"args\":[{\"op\":\"===\",\"args\":[{\"op\":\"typeof\",\"args\":[{\"local\":\"current\"}]},{\"v\":\"object\"}]},{\"local\":\"current\"}]},{\"get\":{\"local\":\"current\"},\"key\":{\"local\":\"key\"}},{\"v\":{\"$u\":1}}]}]}}}} (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("walkPointer_walkPointer", &[s("/obj/person/name"), obj(vec![("obj", obj(vec![("person", obj(vec![("name", s("Jane"))]))]))]), { lambda(move |args: &[V]| -> R { let l_current: V = arg(args, 0); let l_key: V = arg(args, 1); Ok((if rt::truthy(&port_call("js.Array.isArray", &[l_current.clone()])?) { { let l_index: V = port_call("js.Number", &[l_key.clone()])?; (if rt::truthy(&port_call("js.Number.isNaN", &[l_index.clone()])?) { V::Undef } else { get_key(&l_current.clone(), &l_index.clone(), false)? }) } } else { (if rt::truthy(&{ let t = op("===", &[op("typeof", &[l_current.clone()])?, s("object")])?; if rt::truthy(&t) { l_current.clone() } else { t } }) { get_key(&l_current.clone(), &l_key.clone(), false)? } else { V::Undef }) })) }) }])?) })();
        expect("toBe", got, Some(s("Jane")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › walkPointer() {"pointer":"/obj/person/address/city","data":{"obj":{"person":{}}},"value":{"$u":1},"pick":{"$fn":"pick","at":"packages/json-pointer/src/walkPointer/walkPointer.test.ts:4","source":"function pick(current: unknown, key: string | number) {\n if (Array.isArray(current)) {\n const index = Number(key)\n if (Number.isNaN(index)) {\n return undefined\n }\n return current[index]\n } else if (typeof current === 'object' && current) {\n return current[key]\n }\n return undefined\n}","term":{"lambda":["current","key"],"body":{"op":"?:","args":[{"port":"js.Array.isArray","args":[{"local":"current"}]},{"bind":"index","be":{"port":"js.Number","args":[{"local":"key"}]},"in":{"op":"?:","args":[{"port":"js.Number.isNaN","args":[{"local":"index"}]},{"v":{"$u":1}},{"get":{"local":"current"},"key":{"local":"index"}}]}},{"op":"?:","args":[{"op":"&&","args":[{"op":"===","args":[{"op":"typeof","args":[{"local":"current"}]},{"v":"object"}]},{"local":"current"}]},{"get":{"local":"current"},"key":{"local":"key"}},{"v":{"$u":1}}]}]}}}}
/// (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)
#[test]
fn walk_pointer__walkpointer_walkpointer_line_2() {
    let test = "JSONPointer › walkPointer() {\"pointer\":\"/obj/person/address/city\",\"data\":{\"obj\":{\"person\":{}}},\"value\":{\"$u\":1},\"pick\":{\"$fn\":\"pick\",\"at\":\"packages/json-pointer/src/walkPointer/walkPointer.test.ts:4\",\"source\":\"function pick(current: unknown, key: string | number) {\\n    if (Array.isArray(current)) {\\n        const index = Number(key)\\n        if (Number.isNaN(index)) {\\n            return undefined\\n        }\\n        return current[index]\\n    } else if (typeof current === 'object' && current) {\\n        return current[key]\\n    }\\n    return undefined\\n}\",\"term\":{\"lambda\":[\"current\",\"key\"],\"body\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Array.isArray\",\"args\":[{\"local\":\"current\"}]},{\"bind\":\"index\",\"be\":{\"port\":\"js.Number\",\"args\":[{\"local\":\"key\"}]},\"in\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Number.isNaN\",\"args\":[{\"local\":\"index\"}]},{\"v\":{\"$u\":1}},{\"get\":{\"local\":\"current\"},\"key\":{\"local\":\"index\"}}]}},{\"op\":\"?:\",\"args\":[{\"op\":\"&&\",\"args\":[{\"op\":\"===\",\"args\":[{\"op\":\"typeof\",\"args\":[{\"local\":\"current\"}]},{\"v\":\"object\"}]},{\"local\":\"current\"}]},{\"get\":{\"local\":\"current\"},\"key\":{\"local\":\"key\"}},{\"v\":{\"$u\":1}}]}]}}}} (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("walkPointer_walkPointer", &[s("/obj/person/address/city"), obj(vec![("obj", obj(vec![("person", obj(vec![]))]))]), { lambda(move |args: &[V]| -> R { let l_current: V = arg(args, 0); let l_key: V = arg(args, 1); Ok((if rt::truthy(&port_call("js.Array.isArray", &[l_current.clone()])?) { { let l_index: V = port_call("js.Number", &[l_key.clone()])?; (if rt::truthy(&port_call("js.Number.isNaN", &[l_index.clone()])?) { V::Undef } else { get_key(&l_current.clone(), &l_index.clone(), false)? }) } } else { (if rt::truthy(&{ let t = op("===", &[op("typeof", &[l_current.clone()])?, s("object")])?; if rt::truthy(&t) { l_current.clone() } else { t } }) { get_key(&l_current.clone(), &l_key.clone(), false)? } else { V::Undef }) })) }) }])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › walkPointer() {"pointer":"/arr/1","data":{"children":{"arr":{"children":[1,2]}}},"value":2,"pick":{"$fn":"pickChildren","at":"packages/json-pointer/src/walkPointer/walkPointer.test.ts:17","source":"function pickChildren(current: unknown, key: string | number) {\n if (!current || typeof current !== 'object') return undefined\n const d = current as { children?: object | unknown[] }\n if (Array.isArray(d.children)) {\n const index = Number(key)\n if (Number.isNaN(index)) {\n return undefined\n }\n return d.children[index]\n } else if (typeof d.children === 'object' && d.children) {\n return d.children[key]\n }\n return undefined\n}","term":{"lambda":["current","key"],"body":{"op":"?:","args":[{"op":"||","args":[{"op":"!","args":[{"local":"current"}]},{"op":"!==","args":[{"op":"typeof","args":[{"local":"current"}]},{"v":"object"}]}]},{"v":{"$u":1}},{"bind":"d","be":{"local":"current"},"in":{"op":"?:","args":[{"port":"js.Array.isArray","args":[{"get":{"local":"d"},"key":"children"}]},{"bind":"index","be":{"port":"js.Number","args":[{"local":"key"}]},"in":{"op":"?:","args":[{"port":"js.Number.isNaN","args":[{"local":"index"}]},{"v":{"$u":1}},{"get":{"get":{"local":"d"},"key":"children"},"key":{"local":"index"}}]}},{"op":"?:","args":[{"op":"&&","args":[{"op":"===","args":[{"op":"typeof","args":[{"get":{"local":"d"},"key":"children"}]},{"v":"object"}]},{"get":{"local":"d"},"key":"children"}]},{"get":{"get":{"local":"d"},"key":"children"},"key":{"local":"key"}},{"v":{"$u":1}}]}]}}]}}}}
/// (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)
#[test]
fn walk_pointer__walkpointer_walkpointer_line_3() {
    let test = "JSONPointer › walkPointer() {\"pointer\":\"/arr/1\",\"data\":{\"children\":{\"arr\":{\"children\":[1,2]}}},\"value\":2,\"pick\":{\"$fn\":\"pickChildren\",\"at\":\"packages/json-pointer/src/walkPointer/walkPointer.test.ts:17\",\"source\":\"function pickChildren(current: unknown, key: string | number) {\\n    if (!current || typeof current !== 'object') return undefined\\n    const d = current as { children?: object | unknown[] }\\n    if (Array.isArray(d.children)) {\\n        const index = Number(key)\\n        if (Number.isNaN(index)) {\\n            return undefined\\n        }\\n        return d.children[index]\\n    } else if (typeof d.children === 'object' && d.children) {\\n        return d.children[key]\\n    }\\n    return undefined\\n}\",\"term\":{\"lambda\":[\"current\",\"key\"],\"body\":{\"op\":\"?:\",\"args\":[{\"op\":\"||\",\"args\":[{\"op\":\"!\",\"args\":[{\"local\":\"current\"}]},{\"op\":\"!==\",\"args\":[{\"op\":\"typeof\",\"args\":[{\"local\":\"current\"}]},{\"v\":\"object\"}]}]},{\"v\":{\"$u\":1}},{\"bind\":\"d\",\"be\":{\"local\":\"current\"},\"in\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Array.isArray\",\"args\":[{\"get\":{\"local\":\"d\"},\"key\":\"children\"}]},{\"bind\":\"index\",\"be\":{\"port\":\"js.Number\",\"args\":[{\"local\":\"key\"}]},\"in\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Number.isNaN\",\"args\":[{\"local\":\"index\"}]},{\"v\":{\"$u\":1}},{\"get\":{\"get\":{\"local\":\"d\"},\"key\":\"children\"},\"key\":{\"local\":\"index\"}}]}},{\"op\":\"?:\",\"args\":[{\"op\":\"&&\",\"args\":[{\"op\":\"===\",\"args\":[{\"op\":\"typeof\",\"args\":[{\"get\":{\"local\":\"d\"},\"key\":\"children\"}]},{\"v\":\"object\"}]},{\"get\":{\"local\":\"d\"},\"key\":\"children\"}]},{\"get\":{\"get\":{\"local\":\"d\"},\"key\":\"children\"},\"key\":{\"local\":\"key\"}},{\"v\":{\"$u\":1}}]}]}}]}}}} (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("walkPointer_walkPointer", &[s("/arr/1"), obj(vec![("children", obj(vec![("arr", obj(vec![("children", arr(vec![n(1.0), n(2.0)]))]))]))]), { lambda(move |args: &[V]| -> R { let l_current: V = arg(args, 0); let l_key: V = arg(args, 1); Ok((if rt::truthy(&{ let t = op("!", &[l_current.clone()])?; if rt::truthy(&t) { t } else { op("!==", &[op("typeof", &[l_current.clone()])?, s("object")])? } }) { V::Undef } else { { let l_d: V = l_current.clone(); (if rt::truthy(&port_call("js.Array.isArray", &[get_key(&l_d.clone(), &s("children"), false)?])?) { { let l_index: V = port_call("js.Number", &[l_key.clone()])?; (if rt::truthy(&port_call("js.Number.isNaN", &[l_index.clone()])?) { V::Undef } else { get_key(&get_key(&l_d.clone(), &s("children"), false)?, &l_index.clone(), false)? }) } } else { (if rt::truthy(&{ let t = op("===", &[op("typeof", &[get_key(&l_d.clone(), &s("children"), false)?])?, s("object")])?; if rt::truthy(&t) { get_key(&l_d.clone(), &s("children"), false)? } else { t } }) { get_key(&get_key(&l_d.clone(), &s("children"), false)?, &l_key.clone(), false)? } else { V::Undef }) }) } })) }) }])?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// JSONPointer › walkPointer() {"pointer":"/obj/person/name","data":{"children":{"obj":{"children":{"person":{"children":{"name":"Jane"}}}}}},"value":"Jane","pick":{"$fn":"pickChildren","at":"packages/json-pointer/src/walkPointer/walkPointer.test.ts:17","source":"function pickChildren(current: unknown, key: string | number) {\n if (!current || typeof current !== 'object') return undefined\n const d = current as { children?: object | unknown[] }\n if (Array.isArray(d.children)) {\n const index = Number(key)\n if (Number.isNaN(index)) {\n return undefined\n }\n return d.children[index]\n } else if (typeof d.children === 'object' && d.children) {\n return d.children[key]\n }\n return undefined\n}","term":{"lambda":["current","key"],"body":{"op":"?:","args":[{"op":"||","args":[{"op":"!","args":[{"local":"current"}]},{"op":"!==","args":[{"op":"typeof","args":[{"local":"current"}]},{"v":"object"}]}]},{"v":{"$u":1}},{"bind":"d","be":{"local":"current"},"in":{"op":"?:","args":[{"port":"js.Array.isArray","args":[{"get":{"local":"d"},"key":"children"}]},{"bind":"index","be":{"port":"js.Number","args":[{"local":"key"}]},"in":{"op":"?:","args":[{"port":"js.Number.isNaN","args":[{"local":"index"}]},{"v":{"$u":1}},{"get":{"get":{"local":"d"},"key":"children"},"key":{"local":"index"}}]}},{"op":"?:","args":[{"op":"&&","args":[{"op":"===","args":[{"op":"typeof","args":[{"get":{"local":"d"},"key":"children"}]},{"v":"object"}]},{"get":{"local":"d"},"key":"children"}]},{"get":{"get":{"local":"d"},"key":"children"},"key":{"local":"key"}},{"v":{"$u":1}}]}]}}]}}}}
/// (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)
#[test]
fn walk_pointer__walkpointer_walkpointer_line_4() {
    let test = "JSONPointer › walkPointer() {\"pointer\":\"/obj/person/name\",\"data\":{\"children\":{\"obj\":{\"children\":{\"person\":{\"children\":{\"name\":\"Jane\"}}}}}},\"value\":\"Jane\",\"pick\":{\"$fn\":\"pickChildren\",\"at\":\"packages/json-pointer/src/walkPointer/walkPointer.test.ts:17\",\"source\":\"function pickChildren(current: unknown, key: string | number) {\\n    if (!current || typeof current !== 'object') return undefined\\n    const d = current as { children?: object | unknown[] }\\n    if (Array.isArray(d.children)) {\\n        const index = Number(key)\\n        if (Number.isNaN(index)) {\\n            return undefined\\n        }\\n        return d.children[index]\\n    } else if (typeof d.children === 'object' && d.children) {\\n        return d.children[key]\\n    }\\n    return undefined\\n}\",\"term\":{\"lambda\":[\"current\",\"key\"],\"body\":{\"op\":\"?:\",\"args\":[{\"op\":\"||\",\"args\":[{\"op\":\"!\",\"args\":[{\"local\":\"current\"}]},{\"op\":\"!==\",\"args\":[{\"op\":\"typeof\",\"args\":[{\"local\":\"current\"}]},{\"v\":\"object\"}]}]},{\"v\":{\"$u\":1}},{\"bind\":\"d\",\"be\":{\"local\":\"current\"},\"in\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Array.isArray\",\"args\":[{\"get\":{\"local\":\"d\"},\"key\":\"children\"}]},{\"bind\":\"index\",\"be\":{\"port\":\"js.Number\",\"args\":[{\"local\":\"key\"}]},\"in\":{\"op\":\"?:\",\"args\":[{\"port\":\"js.Number.isNaN\",\"args\":[{\"local\":\"index\"}]},{\"v\":{\"$u\":1}},{\"get\":{\"get\":{\"local\":\"d\"},\"key\":\"children\"},\"key\":{\"local\":\"index\"}}]}},{\"op\":\"?:\",\"args\":[{\"op\":\"&&\",\"args\":[{\"op\":\"===\",\"args\":[{\"op\":\"typeof\",\"args\":[{\"get\":{\"local\":\"d\"},\"key\":\"children\"}]},{\"v\":\"object\"}]},{\"get\":{\"local\":\"d\"},\"key\":\"children\"}]},{\"get\":{\"get\":{\"local\":\"d\"},\"key\":\"children\"},\"key\":{\"local\":\"key\"}},{\"v\":{\"$u\":1}}]}]}}]}}}} (packages/json-pointer/src/walkPointer/walkPointer.test.ts:67)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("walkPointer_walkPointer", &[s("/obj/person/name"), obj(vec![("children", obj(vec![("obj", obj(vec![("children", obj(vec![("person", obj(vec![("children", obj(vec![("name", s("Jane"))]))]))]))]))]))]), { lambda(move |args: &[V]| -> R { let l_current: V = arg(args, 0); let l_key: V = arg(args, 1); Ok((if rt::truthy(&{ let t = op("!", &[l_current.clone()])?; if rt::truthy(&t) { t } else { op("!==", &[op("typeof", &[l_current.clone()])?, s("object")])? } }) { V::Undef } else { { let l_d: V = l_current.clone(); (if rt::truthy(&port_call("js.Array.isArray", &[get_key(&l_d.clone(), &s("children"), false)?])?) { { let l_index: V = port_call("js.Number", &[l_key.clone()])?; (if rt::truthy(&port_call("js.Number.isNaN", &[l_index.clone()])?) { V::Undef } else { get_key(&get_key(&l_d.clone(), &s("children"), false)?, &l_index.clone(), false)? }) } } else { (if rt::truthy(&{ let t = op("===", &[op("typeof", &[get_key(&l_d.clone(), &s("children"), false)?])?, s("object")])?; if rt::truthy(&t) { get_key(&l_d.clone(), &s("children"), false)? } else { t } }) { get_key(&get_key(&l_d.clone(), &s("children"), false)?, &l_key.clone(), false)? } else { V::Undef }) }) } })) }) }])?) })();
        expect("toBe", got, Some(s("Jane")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}
