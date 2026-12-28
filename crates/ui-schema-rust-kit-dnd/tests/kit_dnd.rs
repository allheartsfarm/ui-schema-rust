//! The unit tests of `@ui-schema/kit-dnd`, translated to Rust: each assertion of the original's test files, with the test's
//! own steps before it, checks the same values with the same matcher.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
#![allow(unused_variables, unused_mut, unused_parens, unused_braces, unreachable_code, clippy::all)]
mod support;
use support::*;

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[[]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[[]]}}, false)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_80() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]}}, false) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":1,"toDataKeys":{"$port":"immutable.List","args":[[]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[[]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_1() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":1,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(1.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[[]]},"fromIndex":1,"fromDataKeys":{"$port":"immutable.List","args":[[]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_2() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]},\"fromIndex\":1,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![])])?), ("fromIndex", n(1.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[[]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[["a"]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_3() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[["a"]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[[]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_4() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[["a"]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[["a"]]}}, false)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_5() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]}}, false) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":1,"toDataKeys":{"$port":"immutable.List","args":[["a"]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[["a"]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_6() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":1,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(1.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[["a"]]},"fromIndex":1,"fromDataKeys":{"$port":"immutable.List","args":[["a"]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_7() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]},\"fromIndex\":1,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?), ("fromIndex", n(1.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[["b"]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[["a"]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_8() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"b\"]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![s("b")])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// checkIsOtherTarget › checkIsOtherTarget({"toIndex":0,"toDataKeys":{"$port":"immutable.List","args":[["a"]]},"fromIndex":0,"fromDataKeys":{"$port":"immutable.List","args":[["b"]]}}, true)
/// (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)
#[test]
fn check_is_other_target__utils_checkisothertarget_checkisothertarget_line_9() {
    let test = "checkIsOtherTarget › checkIsOtherTarget({\"toIndex\":0,\"toDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"a\"]]},\"fromIndex\":0,\"fromDataKeys\":{\"$port\":\"immutable.List\",\"args\":[[\"b\"]]}}, true) (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("checkIsOtherTarget_checkIsOtherTarget", &[obj(vec![("toIndex", n(0.0)), ("toDataKeys", port_call("immutable.List", &[arr(vec![s("a")])])?), ("fromIndex", n(0.0)), ("fromDataKeys", port_call("immutable.List", &[arr(vec![s("b")])])?)])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// calcIntentPos › calcIntentPos(undefined, undefined) (row 0)
/// (packages/kit-dnd/src/calcIntentPos/calcIntentPos.test.ts:69)
#[test]
fn dnd_intents__calcintentpos_calcintentpos_line_69() {
    let test = "calcIntentPos › calcIntentPos(undefined, undefined) (row 0) (packages/kit-dnd/src/calcIntentPos/calcIntentPos.test.ts:69)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("initialClientX", n(0.0)), ("initialClientY", n(0.0)), ("clientX", n(0.0)), ("clientY", n(0.0)), ("targetHeight", n(0.0)), ("targetWidth", n(0.0)), ("targetX", n(0.0)), ("targetY", n(0.0))]), obj(vec![("colX", n(f64::NAN)), ("colY", n(f64::NAN)), ("edgeX", s("left")), ("edgeY", s("top")), ("posQuarter", V::Undef), ("x", get_key(&module_value("KitDnd_DndIntents_value")?, &s("same"), false)?), ("y", get_key(&module_value("KitDnd_DndIntents_value")?, &s("same"), false)?)])]);
        let l_value: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_intent: V = call("calcIntentPos_calcIntentPos", &[l_value.clone()])?;
        let got: R = (|| -> R { Ok(l_intent.clone()) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// calcIntentPos › calcIntentPos(undefined, undefined) (row 1)
/// (packages/kit-dnd/src/calcIntentPos/calcIntentPos.test.ts:69)
#[test]
fn dnd_intents__calcintentpos_calcintentpos_line_1() {
    let test = "calcIntentPos › calcIntentPos(undefined, undefined) (row 1) (packages/kit-dnd/src/calcIntentPos/calcIntentPos.test.ts:69)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("initialClientX", n(0.0)), ("initialClientY", n(0.0)), ("clientX", n(5.0)), ("clientY", n(20.0)), ("targetHeight", n(50.0)), ("targetWidth", n(600.0)), ("targetX", n(0.0)), ("targetY", n(10.0))]), obj(vec![("colX", n(0.0)), ("colY", n(2.0)), ("edgeX", s("left")), ("edgeY", V::Undef), ("posQuarter", s("top-left")), ("x", get_key(&module_value("KitDnd_DndIntents_value")?, &s("right"), false)?), ("y", get_key(&module_value("KitDnd_DndIntents_value")?, &s("down"), false)?)])]);
        let l_value: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_intent: V = call("calcIntentPos_calcIntentPos", &[l_value.clone()])?;
        let got: R = (|| -> R { Ok(l_intent.clone()) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// calcIntentPos › calcIntentPos(undefined, undefined) (row 2)
/// (packages/kit-dnd/src/calcIntentPos/calcIntentPos.test.ts:69)
#[test]
fn dnd_intents__calcintentpos_calcintentpos_line_2() {
    let test = "calcIntentPos › calcIntentPos(undefined, undefined) (row 2) (packages/kit-dnd/src/calcIntentPos/calcIntentPos.test.ts:69)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("initialClientX", n(0.0)), ("initialClientY", n(0.0)), ("clientX", n(595.0)), ("clientY", n(55.0)), ("targetHeight", n(50.0)), ("targetWidth", n(600.0)), ("targetX", n(0.0)), ("targetY", n(10.0))]), obj(vec![("colX", n(12.0)), ("colY", n(11.0)), ("edgeX", s("right")), ("edgeY", s("bottom")), ("posQuarter", s("bottom-right")), ("x", get_key(&module_value("KitDnd_DndIntents_value")?, &s("right"), false)?), ("y", get_key(&module_value("KitDnd_DndIntents_value")?, &s("down"), false)?)])]);
        let l_value: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_intent: V = call("calcIntentPos_calcIntentPos", &[l_value.clone()])?;
        let got: R = (|| -> R { Ok(l_intent.clone()) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}
