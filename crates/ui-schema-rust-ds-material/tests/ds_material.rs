//! The unit tests of `@ui-schema/ds-material`, translated to Rust: each assertion of the original's test files, with the test's
//! own steps before it, checks the same values with the same matcher.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
#![allow(unused_variables, unused_mut, unused_parens, unused_braces, unreachable_code, clippy::all)]
mod support;
use support::*;

/// LocaleHelperText › ValidityHelperText
/// (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.test.tsx:22)
#[test]
fn mock_schema_meta_provider__component_localehelpertext_localehelpertext_line_22() {
    let test = "LocaleHelperText › ValidityHelperText (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.test.tsx:22)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText", "ValidityHelperText")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![("type", s("string")), ("widget", s("Text"))])])?), ("errors", call("createMap_createOrdered", &[arr(vec![obj(vec![("error", s("demo-err")), ("context", obj(vec![("dummy", V::Bool(true))]))])])])?), ("showValidity", V::Bool(true))])])?])?])?;
        let l_queryByText: V = get_key(&l__36_0.clone(), &s("queryByText"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[invoke(&l_queryByText.clone(), &[s("error.demo-err")])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// LocaleHelperText › ValidityHelperText no err
/// (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.test.tsx:34)
#[test]
fn mock_schema_meta_provider__component_localehelpertext_localehelpertext_line_34() {
    let test = "LocaleHelperText › ValidityHelperText no err (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.test.tsx:34)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText", "ValidityHelperText")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![("type", s("string")), ("widget", s("Text"))])])?), ("errors", call("createMap_createOrdered", &[arr(vec![obj(vec![("error", s("demo-err")), ("context", obj(vec![("dummy", V::Bool(true))]))])])])?), ("showValidity", V::Bool(false))])])?])?])?;
        let l_queryByText: V = get_key(&l__36_0.clone(), &s("queryByText"), false)?;
        let got: R = (|| -> R { Ok(op("===", &[invoke(&l_queryByText.clone(), &[s("browser-error")])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// LocaleHelperText › ValidityHelperText browser
/// (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.test.tsx:47)
#[test]
fn mock_schema_meta_provider__component_localehelpertext_localehelpertext_line_47() {
    let test = "LocaleHelperText › ValidityHelperText browser (packages/ds-material/src/Component/LocaleHelperText/LocaleHelperText.test.tsx:47)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText", "ValidityHelperText")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![("tBy", s("browser"))])])?), ("browserError", port_call("framework.element", &[s("span"), V::Null, s("browser-error")])?)])])?])?])?;
        let l_queryByText: V = get_key(&l__36_0.clone(), &s("queryByText"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[invoke(&l_queryByText.clone(), &[s("browser-error")])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:7)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_7() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:7)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("10"), s("number")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:8)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_8() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:8)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("010"), s("number")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:9)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_9() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:9)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("0"), s("number")])?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:10)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_10() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:10)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[n(0.0), s("number")])?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:11)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_11() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:11)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("0.01"), s("number")])?) })();
        expect("toBe", got, Some(n(0.01)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:12)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_12() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:12)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("0.00001"), s("number")])?) })();
        expect("toBe", got, Some(n(0.00001)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:13)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_13() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:13)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[n(0.458), s("number")])?) })();
        expect("toBe", got, Some(n(0.458)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:14)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_14() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:14)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("10"), s("integer")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:15)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_15() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:15)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("010"), s("integer")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:16)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_16() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("010000000"), s("integer")])?) })();
        expect("toBe", got, Some(n(10000000.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:17)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_17() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("0"), s("integer")])?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:18)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_18() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[n(0.0), s("number")])?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:19)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_19() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:19)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s(""), s("number")])?) })();
        expect("toBe", got, Some(s("")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:20)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_20() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:20)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("010"), s("string")])?) })();
        expect("toBe", got, Some(s("010")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// convertStringToNumber › convertStringToNumber
/// (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:21)
#[test]
fn convert_string_to_number__utils_convertstringtonumber_convertstringtonumber_line_21() {
    let test = "convertStringToNumber › convertStringToNumber (packages/ds-material/src/Utils/convertStringToNumber/convertStringToNumber.test.tsx:21)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("convertStringToNumber_convertStringToNumber", &[s("a010"), s("number")])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_340() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[V::Undef])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_341() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[V::Undef])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_1() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string"))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_2() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string"))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_3() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("enum", arr(vec![s("a"), s("b")]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("a"), s("b")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_4() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("enum", arr(vec![s("a"), s("b")]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("a")), ("text", s("widget.field.enum.a")), ("fallback", s("A")), ("context", obj(vec![("relative", arr(vec![s("enum"), s("a")]))])), ("schema", obj(vec![("type", s("string")), ("enum", arr(vec![s("a"), s("b")]))]))]), obj(vec![("value", s("b")), ("text", s("widget.field.enum.b")), ("fallback", s("B")), ("context", obj(vec![("relative", arr(vec![s("enum"), s("b")]))])), ("schema", obj(vec![("type", s("string")), ("enum", arr(vec![s("a"), s("b")]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_5() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("enum", arr(vec![n(1.0), n(2.0), n(10.0)]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![n(1.0), n(2.0), n(10.0)])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_6() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("number")), ("enum", arr(vec![n(1.0), n(2.0), n(10.0)]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", n(1.0)), ("text", s("widget.field.enum.1")), ("fallback", s("1")), ("context", obj(vec![("relative", arr(vec![s("enum"), n(1.0)]))])), ("schema", obj(vec![("type", s("number")), ("enum", arr(vec![n(1.0), n(2.0), n(10.0)]))]))]), obj(vec![("value", n(2.0)), ("text", s("widget.field.enum.2")), ("fallback", s("2")), ("context", obj(vec![("relative", arr(vec![s("enum"), n(2.0)]))])), ("schema", obj(vec![("type", s("number")), ("enum", arr(vec![n(1.0), n(2.0), n(10.0)]))]))]), obj(vec![("value", n(10.0)), ("text", s("widget.field.enum.10")), ("fallback", s("10")), ("context", obj(vec![("relative", arr(vec![s("enum"), n(10.0)]))])), ("schema", obj(vec![("type", s("number")), ("enum", arr(vec![n(1.0), n(2.0), n(10.0)]))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_7() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("enum", arr(vec![s("option_a"), s("option_b")])), ("ttEnum", s("upper"))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("option_a"), s("option_b")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_8() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("enum", arr(vec![s("option_a"), s("option_b")])), ("ttEnum", s("upper"))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("option_a")), ("text", s("widget.field.enum.option_a")), ("fallback", s("OPTION_A")), ("context", obj(vec![("relative", arr(vec![s("enum"), s("option_a")]))])), ("schema", obj(vec![("type", s("string")), ("enum", arr(vec![s("option_a"), s("option_b")])), ("ttEnum", s("upper"))]))]), obj(vec![("value", s("option_b")), ("text", s("widget.field.enum.option_b")), ("fallback", s("OPTION_B")), ("context", obj(vec![("relative", arr(vec![s("enum"), s("option_b")]))])), ("schema", obj(vec![("type", s("string")), ("enum", arr(vec![s("option_a"), s("option_b")])), ("ttEnum", s("upper"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_9() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("Option A"))]), obj(vec![("const", s("b")), ("title", s("Option B"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("a"), s("b")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_10() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("Option A"))]), obj(vec![("const", s("b")), ("title", s("Option B"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("a")), ("text", s("Option A")), ("fallback", s("Option A")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("a")), ("title", s("Option A"))]))]), obj(vec![("value", s("b")), ("text", s("Option B")), ("fallback", s("Option B")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("b")), ("title", s("Option B"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_11() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("const", s("a")), ("title", s("Option A"))]), obj(vec![("const", s("b")), ("title", s("Option B"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("a"), s("b")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_12() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("anyOf", arr(vec![obj(vec![("const", s("a")), ("title", s("Option A"))]), obj(vec![("const", s("b")), ("title", s("Option B"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("a")), ("text", s("Option A")), ("fallback", s("Option A")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("a")), ("title", s("Option A"))]))]), obj(vec![("value", s("b")), ("text", s("Option B")), ("fallback", s("Option B")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("b")), ("title", s("Option B"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_13() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("ttEnum", s("upper")), ("oneOf", arr(vec![obj(vec![("const", s("val-a"))]), obj(vec![("const", s("val-b")), ("title", s("Value B"))]), obj(vec![("const", s("val-c")), ("tt", V::Bool(true))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("val-a"), s("val-b"), s("val-c")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_14() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("ttEnum", s("upper")), ("oneOf", arr(vec![obj(vec![("const", s("val-a"))]), obj(vec![("const", s("val-b")), ("title", s("Value B"))]), obj(vec![("const", s("val-c")), ("tt", V::Bool(true))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("val-a")), ("text", s("val-a")), ("fallback", s("VAL-A")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("val-a"))]))]), obj(vec![("value", s("val-b")), ("text", s("Value B")), ("fallback", s("Value B")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("val-b")), ("title", s("Value B"))]))]), obj(vec![("value", s("val-c")), ("text", s("val-c")), ("fallback", s("Val C")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("val-c")), ("tt", V::Bool(true))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_15() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("First A"))]), obj(vec![("const", s("b")), ("title", s("Option B"))]), obj(vec![("const", s("a")), ("title", s("Second A"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("a"), s("b")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_16() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("First A"))]), obj(vec![("const", s("b")), ("title", s("Option B"))]), obj(vec![("const", s("a")), ("title", s("Second A"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("a")), ("text", s("First A")), ("fallback", s("First A")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("a")), ("title", s("First A"))]))]), obj(vec![("value", s("b")), ("text", s("Option B")), ("fallback", s("Option B")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("b")), ("title", s("Option B"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_17() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("A"))]), obj(vec![("oneOf", arr(vec![obj(vec![("const", s("b")), ("title", s("B"))]), obj(vec![("const", s("c")), ("title", s("C"))])]))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("a"), s("b"), s("c")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_18() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("A"))]), obj(vec![("oneOf", arr(vec![obj(vec![("const", s("b")), ("title", s("B"))]), obj(vec![("const", s("c")), ("title", s("C"))])]))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("a")), ("text", s("A")), ("fallback", s("A")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("a")), ("title", s("A"))]))]), obj(vec![("value", s("b")), ("text", s("B")), ("fallback", s("B")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("b")), ("title", s("B"))]))]), obj(vec![("value", s("c")), ("text", s("C")), ("fallback", s("C")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("c")), ("title", s("C"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_19() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("anyOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("A"))]), obj(vec![("const", s("b")), ("title", s("B"))])]))]), obj(vec![("const", s("c")), ("title", s("C"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("a"), s("b"), s("c")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_20() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("anyOf", arr(vec![obj(vec![("oneOf", arr(vec![obj(vec![("const", s("a")), ("title", s("A"))]), obj(vec![("const", s("b")), ("title", s("B"))])]))]), obj(vec![("const", s("c")), ("title", s("C"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(arr(vec![obj(vec![("value", s("a")), ("text", s("A")), ("fallback", s("A")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("a")), ("title", s("A"))]))]), obj(vec![("value", s("b")), ("text", s("B")), ("fallback", s("B")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("b")), ("title", s("B"))]))]), obj(vec![("value", s("c")), ("text", s("C")), ("fallback", s("C")), ("context", obj(vec![("relative", arr(vec![s("title")]))])), ("schema", obj(vec![("const", s("c")), ("title", s("C"))]))])])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_21() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("oneOf", arr(vec![]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_22() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("type", s("string")), ("oneOf", arr(vec![]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_23() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:340)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("enumValues"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// useOptionsFromSchema › $# getOptionsFromSchema : $name
/// (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)
#[test]
fn create_ordered__utils_useoptionsfromschema_useoptionsfromschema_line_24() {
    let test = "useOptionsFromSchema › $# getOptionsFromSchema : $name (packages/ds-material/src/Utils/useOptionsFromSchema/useOptionsFromSchema.test.ts:341)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_createOrdered", &[obj(vec![("oneOf", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])]))])])?;
        let l_options: V = call("useOptionsFromSchema_getOptionsFromSchema", &[port_call("immutable.List", &[arr(vec![s("field")])])?, l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_options.clone(), &s("valueSchemas"), false)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:26)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_26() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:27)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_27() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:27)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:28)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_28() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:28)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox"))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:29)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_29() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(get_key(&port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("state", s("invalid"))]), V::Bool(true)])?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:44)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_44() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:44)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:45)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_45() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:45)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:46)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_46() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox"))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:47)
#[test]
fn mock_schema_meta_provider__widgets_textfield_textfield_line_47() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextField/TextField.test.tsx:47)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("ds_material_src_Widgets_TextField_TextField_StringRenderer", "StringRenderer")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op(">", &[get_key(&port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("state", s("invalid"))]), V::Bool(true)])?, &s("length"), false)?, n(0.0)])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:26)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_26() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeFalsy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:27)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_27() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:27)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeFalsy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:28)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_28() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:28)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox"))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:29)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_29() {
    let test = "StringRenderer › renders html (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(get_key(&port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("state", s("invalid"))]), V::Bool(true)])?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:44)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_44() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:44)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeFalsy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:45)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_45() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:45)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeFalsy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:46)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_46() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox"))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRenderer › renders html error
/// (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:47)
#[test]
fn mock_schema_meta_provider__widgets_textfieldcell_textfieldcell_line_47() {
    let test = "StringRenderer › renders html error (packages/ds-material/src/Widgets/TextFieldCell/TextFieldCell.test.tsx:47)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldCell_StringRendererCell", "StringRendererCell")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op(">", &[get_key(&port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("state", s("invalid"))]), V::Bool(true)])?, &s("length"), false)?, n(0.0)])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:26)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_26() {
    let test = "StringRendererDebounced › renders html (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:27)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_27() {
    let test = "StringRendererDebounced › renders html (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:27)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:28)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_28() {
    let test = "StringRendererDebounced › renders html (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:28)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox"))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:29)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_29() {
    let test = "StringRendererDebounced › renders html (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:29)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(false))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(get_key(&port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("state", s("invalid"))]), V::Bool(true)])?, &s("length"), false)?) })();
        expect("toBe", got, Some(n(0.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html error
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:44)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_44() {
    let test = "StringRendererDebounced › renders html error (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:44)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html error
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:45)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_45() {
    let test = "StringRendererDebounced › renders html error (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:45)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("labelled", V::Bool(true))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html error
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:46)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_46() {
    let test = "StringRendererDebounced › renders html error (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op("!==", &[port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox"))]), V::Bool(false)])?, V::Null])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// StringRendererDebounced › renders html error
/// (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:47)
#[test]
fn mock_schema_meta_provider__widgets_textfielddebounced_textfielddebounced_line_47() {
    let test = "StringRendererDebounced › renders html error (packages/ds-material/src/Widgets/TextFieldDebounced/TextFieldDebounced.test.tsx:47)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_0: V = port_call("test.render", &[port_call("framework.element", &[export_value("ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider", "MockSchemaMetaProvider")?, V::Null, port_call("framework.element", &[export_value("TextFieldDebounced_StringRendererDebounced", "StringRendererDebounced")?, obj(vec![("schema", call("createMap_createOrderedMap", &[obj(vec![])])?), ("storeKeys", port_call("immutable.List", &[])?), ("valid", V::Bool(false)), ("showValidity", V::Bool(true))])])?])?])?;
        let l_container: V = get_key(&l__36_0.clone(), &s("container"), false)?;
        let got: R = (|| -> R { Ok(op(">", &[get_key(&port_call("test.find", &[l_container.clone(), obj(vec![("role", s("textbox")), ("state", s("invalid"))]), V::Bool(true)])?, &s("length"), false)?, n(0.0)])?) })();
        expect("toBeTruthy", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}
