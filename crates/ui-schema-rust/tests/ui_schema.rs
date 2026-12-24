//! The unit tests of `@ui-schema/ui-schema`, translated to Rust: each assertion of the original's test files, with the test's
//! own steps before it, checks the same values with the same matcher.
//!
//! Generated from the original's own test files at the pinned commit by the translation pipeline: do not edit
//! by hand. Each test names the original test and its file and line.
#![allow(unused_variables, unused_mut, unused_parens, unused_braces, unreachable_code, clippy::all)]
mod support;
use support::*;

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_486() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-object")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("#"), s("#/properties/tags"), s("#/properties/tags/items"), s("#/properties/description"), s("#/properties/price"), s("#/properties/name")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_488() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-object")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_489() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-object")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_1() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-of-objects")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("#"), s("#/items"), s("#/items/properties/tags"), s("#/items/properties/tags/items"), s("#/items/properties/description"), s("#/items/properties/price"), s("#/items/properties/name")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_2() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-of-objects")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_3() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-of-objects")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_4() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-tuple")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("#"), s("#/prefixItems/2"), s("#/prefixItems/2/items"), s("#/prefixItems/1"), s("#/prefixItems/0")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_5() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-tuple")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_6() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-tuple")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_7() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-tuple-items")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("#"), s("#/items/2"), s("#/items/2/items"), s("#/items/1"), s("#/items/0")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_8() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-tuple-items")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_9() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("simple-array-tuple-items")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_10() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-nested-anchors")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("https://example.org/schemas/example-defs-nested-anchors.json"), s("https://example.org/schemas/example-defs-nested-anchors.json#/properties/order"), s("https://example.org/schemas/example-defs-nested-anchors.json#/properties/order/properties/shipping_address"), s("https://example.org/schemas/example-defs-nested-anchors.json#/properties/order/properties/billing_address"), s("https://example.org/schemas/example-defs-nested-anchors.json#/properties/customer"), s("https://example.org/schemas/example-defs-nested-anchors.json#customer"), s("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/customer/properties/email"), s("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/customer/properties/address"), s("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/customer/properties/name"), s("https://example.org/schemas/example-defs-nested-anchors.json#email"), s("https://example.org/schemas/example-defs-nested-anchors.json#address"), s("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/address/properties/city"), s("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/address/properties/street")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_11() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-nested-anchors")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/address", arr(vec![s("https://example.org/schemas/example-defs-nested-anchors.json#/properties/order/properties/billing_address")])), ("https://example.org/schemas/example-defs-nested-anchors.json#address", arr(vec![s("https://example.org/schemas/example-defs-nested-anchors.json#/properties/order/properties/shipping_address"), s("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/customer/properties/address")])), ("https://example.org/schemas/example-defs-nested-anchors.json#customer", arr(vec![s("https://example.org/schemas/example-defs-nested-anchors.json#/properties/customer")])), ("https://example.org/schemas/example-defs-nested-anchors.json#email", arr(vec![s("https://example.org/schemas/example-defs-nested-anchors.json#/$defs/customer/properties/email")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_12() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-nested-anchors")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_13() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-nested-anchors")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }) { invoke(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("#"), s("#/properties/order"), s("#/properties/order/properties/shipping_address"), s("#/properties/order/properties/billing_address"), s("#/properties/customer"), s("#customer"), s("#/$defs/customer/properties/email"), s("#/$defs/customer/properties/address"), s("#/$defs/customer/properties/name"), s("#email"), s("#address"), s("#/$defs/address/properties/city"), s("#/$defs/address/properties/street")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_14() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-nested-anchors")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }) { invoke(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("#/$defs/address", arr(vec![s("#/properties/order/properties/billing_address")])), ("#address", arr(vec![s("#/properties/order/properties/shipping_address"), s("#/$defs/customer/properties/address")])), ("#customer", arr(vec![s("#/properties/customer")])), ("#email", arr(vec![s("#/$defs/customer/properties/email")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_15() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-nested-anchors")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }) { invoke(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:501)
#[test]
fn create_ordered__schemaresource_schemaresource_line_501() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:501)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-nested-anchors")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }) { invoke(&{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); lambda(move |args: &[V]| -> R { let l_schema: V = arg(args, 0); Ok(method_of(&l_schema.clone(), "delete", &[s("$id")], false)?) }) }, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        for item in items(&port_call("js.Object.entries", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?)? {
            let l_canonical: V = get_key(&item, &n(0.0), false)?;
            let l_branch: V = get_key(&item, &n(1.0), false)?;
            if rt::truthy(&op("!", &[op("in", &[l_canonical.clone(), obj(vec![("#", obj(vec![("canonical", s("#")), ("canonicalLocation", s("#"))])), ("#/properties/order", obj(vec![("canonical", s("#/properties/order")), ("canonicalLocation", s("#/properties/order"))])), ("#/properties/order/properties/shipping_address", obj(vec![("canonical", s("#/properties/order/properties/shipping_address")), ("canonicalLocation", s("#/properties/order/properties/shipping_address"))])), ("#/properties/order/properties/billing_address", obj(vec![("canonical", s("#/properties/order/properties/billing_address")), ("canonicalLocation", s("#/properties/order/properties/billing_address"))])), ("#/properties/customer", obj(vec![("canonical", s("#/properties/customer")), ("canonicalLocation", s("#/properties/customer"))])), ("#customer", obj(vec![("canonical", s("#customer")), ("canonicalLocation", s("#/$defs/customer"))])), ("#/$defs/customer/properties/email", obj(vec![("canonical", s("#/$defs/customer/properties/email")), ("canonicalLocation", s("#/$defs/customer/properties/email"))])), ("#/$defs/customer/properties/address", obj(vec![("canonical", s("#/$defs/customer/properties/address")), ("canonicalLocation", s("#/$defs/customer/properties/address"))])), ("#/$defs/customer/properties/name", obj(vec![("canonical", s("#/$defs/customer/properties/name")), ("canonicalLocation", s("#/$defs/customer/properties/name"))])), ("#email", obj(vec![("canonical", s("#email")), ("canonicalLocation", s("#/$defs/customer/$defs/email"))])), ("#address", obj(vec![("canonical", s("#address")), ("canonicalLocation", s("#/$defs/address"))])), ("#/$defs/address/properties/city", obj(vec![("canonical", s("#/$defs/address/properties/city")), ("canonicalLocation", s("#/$defs/address/properties/city"))])), ("#/$defs/address/properties/street", obj(vec![("canonical", s("#/$defs/address/properties/street")), ("canonicalLocation", s("#/$defs/address/properties/street"))]))])])?])?) { continue; }
            let got: R = (|| -> R { Ok(get_key(&l_branch.clone(), &s("canonical"), false)?) })();
            expect("toMatchObject", got, Some(get_key(&obj(vec![("#", obj(vec![("canonical", s("#")), ("canonicalLocation", s("#"))])), ("#/properties/order", obj(vec![("canonical", s("#/properties/order")), ("canonicalLocation", s("#/properties/order"))])), ("#/properties/order/properties/shipping_address", obj(vec![("canonical", s("#/properties/order/properties/shipping_address")), ("canonicalLocation", s("#/properties/order/properties/shipping_address"))])), ("#/properties/order/properties/billing_address", obj(vec![("canonical", s("#/properties/order/properties/billing_address")), ("canonicalLocation", s("#/properties/order/properties/billing_address"))])), ("#/properties/customer", obj(vec![("canonical", s("#/properties/customer")), ("canonicalLocation", s("#/properties/customer"))])), ("#customer", obj(vec![("canonical", s("#customer")), ("canonicalLocation", s("#/$defs/customer"))])), ("#/$defs/customer/properties/email", obj(vec![("canonical", s("#/$defs/customer/properties/email")), ("canonicalLocation", s("#/$defs/customer/properties/email"))])), ("#/$defs/customer/properties/address", obj(vec![("canonical", s("#/$defs/customer/properties/address")), ("canonicalLocation", s("#/$defs/customer/properties/address"))])), ("#/$defs/customer/properties/name", obj(vec![("canonical", s("#/$defs/customer/properties/name")), ("canonicalLocation", s("#/$defs/customer/properties/name"))])), ("#email", obj(vec![("canonical", s("#email")), ("canonicalLocation", s("#/$defs/customer/$defs/email"))])), ("#address", obj(vec![("canonical", s("#address")), ("canonicalLocation", s("#/$defs/address"))])), ("#/$defs/address/properties/city", obj(vec![("canonical", s("#/$defs/address/properties/city")), ("canonicalLocation", s("#/$defs/address/properties/city"))])), ("#/$defs/address/properties/street", obj(vec![("canonical", s("#/$defs/address/properties/street")), ("canonicalLocation", s("#/$defs/address/properties/street"))]))]), &l_canonical.clone(), false)?), false, test);
        }
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_16() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-ids-nested")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("https://example.org/course-management-schema"), s("https://example.org/course-management-schema#/properties/content"), s("https://example.org/course-management-schema#/properties/lesson"), s("https://example.org/course-management-schema#/properties/module"), s("https://example.org/course-management-schema#/properties/course"), s("https://example.org/course-management-schema#option"), s("https://example.org/course-management-schema#/$defs/option/properties/text"), s("https://example.org/course-management-schema#/$defs/option/properties/optionId"), s("https://example.org/course-management-schema#question"), s("https://example.org/course-management-schema#/$defs/question/properties/correctOptionId"), s("https://example.org/course-management-schema#/$defs/question/properties/options"), s("https://example.org/course-management-schema#/$defs/question/properties/options/items"), s("https://example.org/course-management-schema#/$defs/question/properties/text"), s("https://example.org/course-management-schema#/$defs/question/properties/questionId"), s("https://example.org/course-management-schema#quizContent"), s("https://example.org/course-management-schema#/$defs/quizContent/properties/questions"), s("https://example.org/course-management-schema#/$defs/quizContent/properties/questions/items"), s("https://example.org/course-management-schema#/$defs/quizContent/properties/type"), s("https://example.org/course-management-schema#videoContent"), s("https://example.org/course-management-schema#/$defs/videoContent/properties/duration"), s("https://example.org/course-management-schema#/$defs/videoContent/properties/url"), s("https://example.org/course-management-schema#/$defs/videoContent/properties/type"), s("https://example.org/course-management-schema#textContent"), s("https://example.org/course-management-schema#/$defs/textContent/properties/body"), s("https://example.org/course-management-schema#/$defs/textContent/properties/type"), s("https://example.org/course-management-schema#content"), s("https://example.org/course-management-schema#/$defs/content/oneOf/2"), s("https://example.org/course-management-schema#/$defs/content/oneOf/1"), s("https://example.org/course-management-schema#/$defs/content/oneOf/0"), s("https://example.org/course-management-schema#lesson"), s("https://example.org/course-management-schema#/$defs/lesson/properties/content"), s("https://example.org/course-management-schema#/$defs/lesson/properties/title"), s("https://example.org/course-management-schema#/$defs/lesson/properties/lessonId"), s("https://example.org/course-management-schema#module"), s("https://example.org/course-management-schema#/$defs/module/properties/lessons"), s("https://example.org/course-management-schema#/$defs/module/properties/lessons/items"), s("https://example.org/course-management-schema#/$defs/module/properties/title"), s("https://example.org/course-management-schema#/$defs/module/properties/moduleId"), s("https://example.org/course-management-schema#course"), s("https://example.org/course-management-schema#/$defs/course/properties/modules"), s("https://example.org/course-management-schema#/$defs/course/properties/modules/items"), s("https://example.org/course-management-schema#/$defs/course/properties/description"), s("https://example.org/course-management-schema#/$defs/course/properties/title"), s("https://example.org/course-management-schema#/$defs/course/properties/courseId")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_17() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-ids-nested")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("https://example.org/course-management-schema#content", arr(vec![s("https://example.org/course-management-schema#/properties/content"), s("https://example.org/course-management-schema#/$defs/lesson/properties/content")])), ("https://example.org/course-management-schema#lesson", arr(vec![s("https://example.org/course-management-schema#/properties/lesson"), s("https://example.org/course-management-schema#/$defs/module/properties/lessons/items")])), ("https://example.org/course-management-schema#module", arr(vec![s("https://example.org/course-management-schema#/properties/module"), s("https://example.org/course-management-schema#/$defs/course/properties/modules/items")])), ("https://example.org/course-management-schema#course", arr(vec![s("https://example.org/course-management-schema#/properties/course")])), ("https://example.org/course-management-schema#option", arr(vec![s("https://example.org/course-management-schema#/$defs/question/properties/options/items")])), ("https://example.org/course-management-schema#question", arr(vec![s("https://example.org/course-management-schema#/$defs/quizContent/properties/questions/items")])), ("https://example.org/course-management-schema#quizContent", arr(vec![s("https://example.org/course-management-schema#/$defs/content/oneOf/2")])), ("https://example.org/course-management-schema#textContent", arr(vec![s("https://example.org/course-management-schema#/$defs/content/oneOf/0")])), ("https://example.org/course-management-schema#videoContent", arr(vec![s("https://example.org/course-management-schema#/$defs/content/oneOf/1")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_18() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("defs-ids-nested")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_19() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-remote-main")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("https://example.org/schemas/main-schema.json"), s("https://example.org/schemas/main-schema.json#/properties/shippingAddress"), s("https://example.org/schemas/main-schema.json#/properties/userProfile"), s("https://example.org/schemas/main-schema.json#/properties/userInfo")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_20() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-remote-main")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_21() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-remote-main")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(obj(vec![("https://example.org/schemas/include-schema.json#/properties/profile", arr(vec![s("https://example.org/schemas/main-schema.json#/properties/userProfile")])), ("https://example.org/schemas/include-schema.json#/properties/user", arr(vec![s("https://example.org/schemas/main-schema.json#/properties/userInfo")])), ("https://example.org/schemas/include-schema.json#address", arr(vec![s("https://example.org/schemas/main-schema.json#/properties/shippingAddress")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_22() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-pointer")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("https://example.org/main-schema"), s("https://example.org/account-schema"), s("https://example.org/account-schema#address-schema"), s("https://example.org/account-schema#/properties/address/properties/country"), s("https://example.org/account-schema#/properties/address/properties/city"), s("https://example.org/account-schema#/properties/address/properties/street"), s("https://example.org/account-schema#/properties/accountNumber"), s("https://example.org/account-schema#/$defs/country"), s("https://example.org/main-schema#user"), s("https://example.org/main-schema#profile-schema"), s("https://example.org/main-schema#/properties/user/properties/profile/properties/address"), s("https://example.org/main-schema#/properties/user/properties/profile/properties/email"), s("https://example.org/main-schema#/properties/user/properties/name")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_23() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-pointer")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("https://example.org/account-schema#/$defs/country", arr(vec![s("https://example.org/account-schema#/properties/address/properties/country")])), ("https://example.org/main-schema#/properties/account/properties/address", arr(vec![s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_24() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-pointer")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:501)
#[test]
fn create_ordered__schemaresource_schemaresource_line_25() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:501)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-pointer")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        for item in items(&port_call("js.Object.entries", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?)? {
            let l_canonical: V = get_key(&item, &n(0.0), false)?;
            let l_branch: V = get_key(&item, &n(1.0), false)?;
            if rt::truthy(&op("!", &[op("in", &[l_canonical.clone(), obj(vec![("https://example.org/main-schema", obj(vec![("canonical", s("https://example.org/main-schema")), ("canonicalLocation", s("https://example.org/main-schema"))])), ("https://example.org/account-schema", obj(vec![("canonical", s("https://example.org/account-schema")), ("canonicalLocation", s("https://example.org/account-schema"))])), ("https://example.org/account-schema#address-schema", obj(vec![("canonical", s("https://example.org/account-schema#address-schema")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address"))])), ("https://example.org/account-schema#/properties/address/properties/country", obj(vec![("canonical", s("https://example.org/account-schema#/properties/address/properties/country")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address/properties/country"))])), ("https://example.org/account-schema#/properties/address/properties/city", obj(vec![("canonical", s("https://example.org/account-schema#/properties/address/properties/city")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address/properties/city"))])), ("https://example.org/account-schema#/properties/address/properties/street", obj(vec![("canonical", s("https://example.org/account-schema#/properties/address/properties/street")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address/properties/street"))])), ("https://example.org/account-schema#/properties/accountNumber", obj(vec![("canonical", s("https://example.org/account-schema#/properties/accountNumber")), ("canonicalLocation", s("https://example.org/account-schema#/properties/accountNumber"))])), ("https://example.org/account-schema#/$defs/country", obj(vec![("canonical", s("https://example.org/account-schema#/$defs/country")), ("canonicalLocation", s("https://example.org/account-schema#/$defs/country"))])), ("https://example.org/main-schema#user", obj(vec![("canonical", s("https://example.org/main-schema#user")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user"))])), ("https://example.org/main-schema#profile-schema", obj(vec![("canonical", s("https://example.org/main-schema#profile-schema")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/profile"))])), ("https://example.org/main-schema#/properties/user/properties/profile/properties/address", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/profile/properties/address"))])), ("https://example.org/main-schema#/properties/user/properties/profile/properties/email", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/profile/properties/email")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/profile/properties/email"))])), ("https://example.org/main-schema#/properties/user/properties/name", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/name")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/name"))]))])])?])?) { continue; }
            let got: R = (|| -> R { Ok(get_key(&l_branch.clone(), &s("canonical"), false)?) })();
            expect("toMatchObject", got, Some(get_key(&obj(vec![("https://example.org/main-schema", obj(vec![("canonical", s("https://example.org/main-schema")), ("canonicalLocation", s("https://example.org/main-schema"))])), ("https://example.org/account-schema", obj(vec![("canonical", s("https://example.org/account-schema")), ("canonicalLocation", s("https://example.org/account-schema"))])), ("https://example.org/account-schema#address-schema", obj(vec![("canonical", s("https://example.org/account-schema#address-schema")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address"))])), ("https://example.org/account-schema#/properties/address/properties/country", obj(vec![("canonical", s("https://example.org/account-schema#/properties/address/properties/country")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address/properties/country"))])), ("https://example.org/account-schema#/properties/address/properties/city", obj(vec![("canonical", s("https://example.org/account-schema#/properties/address/properties/city")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address/properties/city"))])), ("https://example.org/account-schema#/properties/address/properties/street", obj(vec![("canonical", s("https://example.org/account-schema#/properties/address/properties/street")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address/properties/street"))])), ("https://example.org/account-schema#/properties/accountNumber", obj(vec![("canonical", s("https://example.org/account-schema#/properties/accountNumber")), ("canonicalLocation", s("https://example.org/account-schema#/properties/accountNumber"))])), ("https://example.org/account-schema#/$defs/country", obj(vec![("canonical", s("https://example.org/account-schema#/$defs/country")), ("canonicalLocation", s("https://example.org/account-schema#/$defs/country"))])), ("https://example.org/main-schema#user", obj(vec![("canonical", s("https://example.org/main-schema#user")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user"))])), ("https://example.org/main-schema#profile-schema", obj(vec![("canonical", s("https://example.org/main-schema#profile-schema")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/profile"))])), ("https://example.org/main-schema#/properties/user/properties/profile/properties/address", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/profile/properties/address"))])), ("https://example.org/main-schema#/properties/user/properties/profile/properties/email", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/profile/properties/email")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/profile/properties/email"))])), ("https://example.org/main-schema#/properties/user/properties/name", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/name")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/name"))]))]), &l_canonical.clone(), false)?), false, test);
        }
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_26() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-remote")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("https://example.org/main-schema"), s("https://example.org/account-schema"), s("https://example.org/address-schema"), s("https://example.org/address-schema#/properties/city"), s("https://example.org/address-schema#/properties/street"), s("https://example.org/account-schema#/properties/accountNumber"), s("https://example.org/main-schema#user"), s("https://example.org/profile-schema"), s("https://example.org/profile-schema#/properties/address"), s("https://example.org/profile-schema#/properties/email"), s("https://example.org/main-schema#/properties/user/properties/name")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_27() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-remote")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("https://example.org/address-schema", arr(vec![s("https://example.org/profile-schema#/properties/address")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_28() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-remote")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:501)
#[test]
fn create_ordered__schemaresource_schemaresource_line_29() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:501)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("ids-embedded-remote")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        for item in items(&port_call("js.Object.entries", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?)? {
            let l_canonical: V = get_key(&item, &n(0.0), false)?;
            let l_branch: V = get_key(&item, &n(1.0), false)?;
            if rt::truthy(&op("!", &[op("in", &[l_canonical.clone(), obj(vec![("https://example.org/main-schema", obj(vec![("canonical", s("https://example.org/main-schema")), ("canonicalLocation", s("https://example.org/main-schema"))])), ("https://example.org/account-schema", obj(vec![("canonical", s("https://example.org/account-schema")), ("canonicalLocation", s("https://example.org/account-schema"))])), ("https://example.org/address-schema", obj(vec![("canonical", s("https://example.org/address-schema")), ("canonicalLocation", s("https://example.org/address-schema"))])), ("https://example.org/address-schema#/properties/city", obj(vec![("canonical", s("https://example.org/address-schema#/properties/city")), ("canonicalLocation", s("https://example.org/address-schema#/properties/city"))])), ("https://example.org/address-schema#/properties/street", obj(vec![("canonical", s("https://example.org/address-schema#/properties/street")), ("canonicalLocation", s("https://example.org/address-schema#/properties/street"))])), ("https://example.org/account-schema#/properties/accountNumber", obj(vec![("canonical", s("https://example.org/account-schema#/properties/accountNumber")), ("canonicalLocation", s("https://example.org/account-schema#/properties/accountNumber"))])), ("https://example.org/main-schema#user", obj(vec![("canonical", s("https://example.org/main-schema#user")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user"))])), ("https://example.org/profile-schema", obj(vec![("canonical", s("https://example.org/profile-schema")), ("canonicalLocation", s("https://example.org/profile-schema"))])), ("https://example.org/profile-schema#/properties/address", obj(vec![("canonical", s("https://example.org/profile-schema#/properties/address")), ("canonicalLocation", s("https://example.org/profile-schema#/properties/address"))])), ("https://example.org/profile-schema#/properties/email", obj(vec![("canonical", s("https://example.org/profile-schema#/properties/email")), ("canonicalLocation", s("https://example.org/profile-schema#/properties/email"))])), ("https://example.org/main-schema#/properties/user/properties/name", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/name")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/name"))]))])])?])?) { continue; }
            let got: R = (|| -> R { Ok(get_key(&l_branch.clone(), &s("canonical"), false)?) })();
            expect("toMatchObject", got, Some(get_key(&obj(vec![("https://example.org/main-schema", obj(vec![("canonical", s("https://example.org/main-schema")), ("canonicalLocation", s("https://example.org/main-schema"))])), ("https://example.org/account-schema", obj(vec![("canonical", s("https://example.org/account-schema")), ("canonicalLocation", s("https://example.org/account-schema"))])), ("https://example.org/address-schema", obj(vec![("canonical", s("https://example.org/address-schema")), ("canonicalLocation", s("https://example.org/address-schema"))])), ("https://example.org/address-schema#/properties/city", obj(vec![("canonical", s("https://example.org/address-schema#/properties/city")), ("canonicalLocation", s("https://example.org/address-schema#/properties/city"))])), ("https://example.org/address-schema#/properties/street", obj(vec![("canonical", s("https://example.org/address-schema#/properties/street")), ("canonicalLocation", s("https://example.org/address-schema#/properties/street"))])), ("https://example.org/account-schema#/properties/accountNumber", obj(vec![("canonical", s("https://example.org/account-schema#/properties/accountNumber")), ("canonicalLocation", s("https://example.org/account-schema#/properties/accountNumber"))])), ("https://example.org/main-schema#user", obj(vec![("canonical", s("https://example.org/main-schema#user")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user"))])), ("https://example.org/profile-schema", obj(vec![("canonical", s("https://example.org/profile-schema")), ("canonicalLocation", s("https://example.org/profile-schema"))])), ("https://example.org/profile-schema#/properties/address", obj(vec![("canonical", s("https://example.org/profile-schema#/properties/address")), ("canonicalLocation", s("https://example.org/profile-schema#/properties/address"))])), ("https://example.org/profile-schema#/properties/email", obj(vec![("canonical", s("https://example.org/profile-schema#/properties/email")), ("canonicalLocation", s("https://example.org/profile-schema#/properties/email"))])), ("https://example.org/main-schema#/properties/user/properties/name", obj(vec![("canonical", s("https://example.org/main-schema#/properties/user/properties/name")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/name"))]))]), &l_canonical.clone(), false)?), false, test);
        }
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)
#[test]
fn create_ordered__schemaresource_schemaresource_line_30() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:486)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("composition-conditional")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("#"), s("#/else"), s("#/else/properties/content"), s("#/then"), s("#/then/properties/content"), s("#/if"), s("#/if/properties/teaser"), s("#/allOf/1"), s("#/allOf/1/properties/meta"), s("#/allOf/0"), s("#/allOf/0/properties/title"), s("#/properties/type"), s("#/properties/type/not")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)
#[test]
fn create_ordered__schemaresource_schemaresource_line_31() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:488)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("composition-conditional")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok(method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("refs"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("refs"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › resourceFromSchema - $file $name
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)
#[test]
fn create_ordered__schemaresource_schemaresource_line_32() {
    let test = "SchemaResource › resourceFromSchema - $file $name (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:489)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), template(&["", ".json"], &[s("composition-conditional")])?])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[(if rt::truthy(&V::Undef) { invoke(&V::Undef, &[l_schemaMap.clone()])? } else { l_schemaMap.clone() })])?;
        let got: R = (|| -> R { Ok((if rt::truthy(&get_key(&l_resource.clone(), &s("unresolved"), false)?) { method_of(&port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("unresolved"), false)?])?, "reduce", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); lambda(move |args: &[V]| -> R { let l_mapped: V = arg(args, 0); let l_canonical: V = arg(args, 1); Ok({ let _ = set_key(&l_mapped.clone(), &l_canonical.clone(), method_of(&get_key(&get_key(&l_resource.clone(), &s("unresolved"), false)?, &l_canonical.clone(), false)?, "map", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); let l_schema = l_schema.clone(); let l_schemaMap = l_schemaMap.clone(); let l_resource = l_resource.clone(); let l_mapped = l_mapped.clone(); let l_canonical = l_canonical.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(get_key(&get_key(&l_b.clone(), &s("canonical"), false)?, &s("canonical"), false)?) }) }], false)?)?; l_mapped.clone() }) }) }, obj(vec![])], false)? } else { V::Undef })) })();
        expect("toStrictEqual", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › findRef
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:514)
#[test]
fn create_ordered__schemaresource_schemaresource_line_514() {
    let test = "SchemaResource › findRef (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:514)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("ids-embedded-pointer.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let l_branchWithRef: V = method_of(&l_resource.clone(), "findRef", &[s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_branchWithRef.clone(), &s("canonical"), true)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("anchor", V::Undef), ("canonical", s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")), ("canonicalLocation", s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")), ("isRoot", V::Undef)])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › findRef
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:520)
#[test]
fn create_ordered__schemaresource_schemaresource_line_520() {
    let test = "SchemaResource › findRef (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:520)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("ids-embedded-pointer.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let l_branchWithRef: V = method_of(&l_resource.clone(), "findRef", &[s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")], false)?;
        let got: R = (|| -> R { Ok(method_of(&method_of(&l_branchWithRef.clone(), "value", &[], true)?, "get", &[s("$ref")], true)?) })();
        expect("toBe", got, Some(s("https://example.org/main-schema#/properties/account/properties/address")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › findRef
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:522)
#[test]
fn create_ordered__schemaresource_schemaresource_line_522() {
    let test = "SchemaResource › findRef (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:522)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("ids-embedded-pointer.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let l_branchWithRef: V = method_of(&l_resource.clone(), "findRef", &[s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")], false)?;
        let l_branchOfRef: V = method_of(&l_resource.clone(), "findRef", &[method_of(&method_of(&l_branchWithRef.clone(), "value", &[], true)?, "get", &[s("$ref")], true)?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_branchOfRef.clone(), &s("canonical"), true)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("anchor", s("address-schema")), ("canonical", s("https://example.org/account-schema#address-schema")), ("canonicalLocation", s("https://example.org/account-schema#/properties/address")), ("isRoot", V::Undef)])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › findRef
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:528)
#[test]
fn create_ordered__schemaresource_schemaresource_line_528() {
    let test = "SchemaResource › findRef (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:528)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("ids-embedded-pointer.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let l_branchWithRef: V = method_of(&l_resource.clone(), "findRef", &[s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")], false)?;
        let l_branchOfRef: V = method_of(&l_resource.clone(), "findRef", &[method_of(&method_of(&l_branchWithRef.clone(), "value", &[], true)?, "get", &[s("$ref")], true)?], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_branchWithRef.clone(), &s("reference"), true)?) })();
        expect("toBeInstanceOf", got, Some(port_value("js.Function")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › findRef
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:529)
#[test]
fn create_ordered__schemaresource_schemaresource_line_529() {
    let test = "SchemaResource › findRef (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:529)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("ids-embedded-pointer.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let l_branchWithRef: V = method_of(&l_resource.clone(), "findRef", &[s("https://example.org/main-schema#/properties/user/properties/profile/properties/address")], false)?;
        let l_branchOfRef: V = method_of(&l_resource.clone(), "findRef", &[method_of(&method_of(&l_branchWithRef.clone(), "value", &[], true)?, "get", &[s("$ref")], true)?], false)?;
        let got: R = (|| -> R { Ok(op("===", &[method_of(&l_branchWithRef.clone(), "reference", &[], true)?, l_branchOfRef.clone()])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › duplicate schema
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:538)
#[test]
fn create_ordered__schemaresource_schemaresource_line_538() {
    let test = "SchemaResource › duplicate schema (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:538)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("defs-nested-anchors-duplicate.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?) })();
        expect("toThrow", got, Some(s("Duplicate schema resource with canonical: https://example.org/schemas/example-defs-nested-anchors.json#address\nfound in: https://example.org/schemas/example-defs-nested-anchors.json#/$defs/address\nalready found in: https://example.org/schemas/example-defs-nested-anchors.json#/properties/order/$defs/address")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › invalid anchor
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:552)
#[test]
fn create_ordered__schemaresource_schemaresource_line_552() {
    let test = "SchemaResource › invalid anchor (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:552)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schemaMap: V = call("createMap_createOrdered", &[obj(vec![("$anchor", s("#root"))])])?;
        let got: R = (|| -> R { Ok(call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?) })();
        expect("toThrow", got, Some(s("Invalid $anchor, must not start with hashtag: #root")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › mixed schema dialect
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:564)
#[test]
fn create_ordered__schemaresource_schemaresource_line_564() {
    let test = "SchemaResource › mixed schema dialect (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:564)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("mixed-dialects.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let got: R = (|| -> R { Ok(port_call("js.Object.keys", &[get_key(&l_resource.clone(), &s("schemas"), false)?])?) })();
        expect("toStrictEqual", got, Some(arr(vec![s("https://example.org/mixed-dialects"), s("https://example.org/mixed-dialects#/properties/customer"), s("https://example.org/mixed-dialects#/properties/product"), s("https://example.org/mixed-dialects#customer"), s("https://example.org/mixed-dialects#/$defs/customer/properties/address"), s("https://example.org/mixed-dialects#/$defs/customer/properties/lastName"), s("https://example.org/mixed-dialects#/$defs/customer/properties/firstName"), s("https://example.org/mixed-dialects#/$defs/customer/properties/customerId"), s("https://example.org/mixed-dialects#address"), s("https://example.org/mixed-dialects#/$defs/customer/$defs/address/properties/zipCode"), s("https://example.org/mixed-dialects#/$defs/customer/$defs/address/properties/city"), s("https://example.org/mixed-dialects#/$defs/customer/$defs/address/properties/street"), s("https://example.org/mixed-dialects#product"), s("https://example.org/mixed-dialects#/$defs/product/properties/price"), s("https://example.org/mixed-dialects#/$defs/product/properties/name"), s("https://example.org/mixed-dialects#/$defs/product/properties/productId")])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › mixed schema dialect
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:583)
#[test]
fn create_ordered__schemaresource_schemaresource_line_583() {
    let test = "SchemaResource › mixed schema dialect (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:583)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("mixed-dialects.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&get_key(&l_resource.clone(), &s("schemas"), false)?, &s("https://example.org/mixed-dialects"), false)?, &s("dialect"), false)?) })();
        expect("toBe", got, Some(s("https://json-schema.org/draft/2020-12/schema")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › mixed schema dialect
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:584)
#[test]
fn create_ordered__schemaresource_schemaresource_line_584() {
    let test = "SchemaResource › mixed schema dialect (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:584)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("mixed-dialects.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&get_key(&l_resource.clone(), &s("schemas"), false)?, &s("https://example.org/mixed-dialects#product"), false)?, &s("dialect"), false)?) })();
        expect("toBe", got, Some(s("https://json-schema.org/draft/2020-12/schema")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › mixed schema dialect
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:585)
#[test]
fn create_ordered__schemaresource_schemaresource_line_585() {
    let test = "SchemaResource › mixed schema dialect (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:585)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("mixed-dialects.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&get_key(&l_resource.clone(), &s("schemas"), false)?, &s("https://example.org/mixed-dialects#customer"), false)?, &s("dialect"), false)?) })();
        expect("toBe", got, Some(s("https://json-schema.org/draft/2019-09/schema")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// SchemaResource › mixed schema dialect
/// (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:586)
#[test]
fn create_ordered__schemaresource_schemaresource_line_586() {
    let test = "SchemaResource › mixed schema dialect (packages/ui-schema/src/SchemaResource/SchemaResource.test.ts:586)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l___dirname: V = port_call("node:path.dirname", &[port_call("node:url.fileURLToPath", &[meta_url("packages/ui-schema/src/SchemaResource/SchemaResource.test.ts")])?])?;
        let l_mocksFolder: V = port_call("node:path.join", &[l___dirname.clone(), s("../../"), s("../json-schema"), s("tests/mocks")])?;
        let l_schema: V = await_v(method_of(&port_call("node:fs/promises.readFile", &[port_call("node:path.join", &[l_mocksFolder.clone(), s("mixed-dialects.json")])?])?, "then", &[{ let l___dirname = l___dirname.clone(); let l_mocksFolder = l_mocksFolder.clone(); lambda(move |args: &[V]| -> R { let l_b: V = arg(args, 0); Ok(port_call("js.JSON.parse", &[method_of(&l_b.clone(), "toString", &[], false)?])?) }) }], false)?)?;
        let l_schemaMap: V = call("createMap_createOrdered", &[l_schema.clone()])?;
        let l_resource: V = call("SchemaResource_resourceFromSchema", &[l_schemaMap.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&get_key(&l_resource.clone(), &s("schemas"), false)?, &s("https://example.org/mixed-dialects#address"), false)?, &s("dialect"), false)?) })();
        expect("toBe", got, Some(s("https://json-schema.org/draft-07/schema")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", undefined)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_46() {
    let test = "beautifyKey › beautifyKey(\"user_name\", undefined) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), V::Undef])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_1() {
    let test = "beautifyKey › beautifyKey(\"user_name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user__name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_2() {
    let test = "beautifyKey › beautifyKey(\"user__name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user__name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user.name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_3() {
    let test = "beautifyKey › beautifyKey(\"user.name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user.name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user-name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_4() {
    let test = "beautifyKey › beautifyKey(\"user-name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user-name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user--name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_5() {
    let test = "beautifyKey › beautifyKey(\"user--name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user--name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user.-_name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_6() {
    let test = "beautifyKey › beautifyKey(\"user.-_name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user.-_name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user.-._name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_7() {
    let test = "beautifyKey › beautifyKey(\"user.-._name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user.-._name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user.-.._name", true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_8() {
    let test = "beautifyKey › beautifyKey(\"user.-.._name\", true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user.-.._name"), V::Bool(true)])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(1, true)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_9() {
    let test = "beautifyKey › beautifyKey(1, true) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(1.0), V::Bool(true)])?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", false)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_10() {
    let test = "beautifyKey › beautifyKey(\"user_name\", false) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), V::Bool(false)])?) })();
        expect("toBe", got, Some(s("user_name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", 0)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_11() {
    let test = "beautifyKey › beautifyKey(\"user_name\", 0) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), n(0.0)])?) })();
        expect("toBe", got, Some(s("user_name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", )
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_12() {
    let test = "beautifyKey › beautifyKey(\"user_name\", ) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), s("")])?) })();
        expect("toBe", got, Some(s("user_name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", not-implemented)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_13() {
    let test = "beautifyKey › beautifyKey(\"user_name\", not-implemented) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), s("not-implemented")])?) })();
        expect("toBe", got, Some(s("user_name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_NAME", lower)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_14() {
    let test = "beautifyKey › beautifyKey(\"user_NAME\", lower) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_NAME"), s("lower")])?) })();
        expect("toBe", got, Some(s("user_name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_NAME", lower-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_15() {
    let test = "beautifyKey › beautifyKey(\"user_NAME\", lower-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_NAME"), s("lower-beauty")])?) })();
        expect("toBe", got, Some(s("user name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", upper)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_16() {
    let test = "beautifyKey › beautifyKey(\"user_name\", upper) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), s("upper")])?) })();
        expect("toBe", got, Some(s("USER_NAME")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", upper-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_17() {
    let test = "beautifyKey › beautifyKey(\"user_name\", upper-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), s("upper-beauty")])?) })();
        expect("toBe", got, Some(s("USER NAME")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(10, lower)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_18() {
    let test = "beautifyKey › beautifyKey(10, lower) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(10.0), s("lower")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(10, lower-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_19() {
    let test = "beautifyKey › beautifyKey(10, lower-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(10.0), s("lower-beauty")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(10, upper)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_20() {
    let test = "beautifyKey › beautifyKey(10, upper) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(10.0), s("upper")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(10, upper-beauty)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_21() {
    let test = "beautifyKey › beautifyKey(10, upper-beauty) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(10.0), s("upper-beauty")])?) })();
        expect("toBe", got, Some(n(10.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_22() {
    let test = "beautifyKey › beautifyKey(\"user_name\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), s("beauty-text")])?) })();
        expect("toBe", got, Some(s("User Name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("-1", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_23() {
    let test = "beautifyKey › beautifyKey(\"-1\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("-1"), s("beauty-text")])?) })();
        expect("toBe", got, Some(s("-1")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("-1.0", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_24() {
    let test = "beautifyKey › beautifyKey(\"-1.0\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("-1.0"), s("beauty-text")])?) })();
        expect("toBe", got, Some(s("-1.0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("1.0", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_25() {
    let test = "beautifyKey › beautifyKey(\"1.0\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("1.0"), s("beauty-text")])?) })();
        expect("toBe", got, Some(s("1.0")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("10", beauty-text)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_26() {
    let test = "beautifyKey › beautifyKey(\"10\", beauty-text) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("10"), s("beauty-text")])?) })();
        expect("toBe", got, Some(s("10")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_27() {
    let test = "beautifyKey › beautifyKey(\"no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("no-start"), s("beauty-igno-lead")])?) })();
        expect("toBe", got, Some(s("No Start")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(".-_no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_28() {
    let test = "beautifyKey › beautifyKey(\".-_no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s(".-_no-start"), s("beauty-igno-lead")])?) })();
        expect("toBe", got, Some(s(".-_No Start")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(".no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_29() {
    let test = "beautifyKey › beautifyKey(\".no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s(".no-start"), s("beauty-igno-lead")])?) })();
        expect("toBe", got, Some(s(".No Start")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("-no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_30() {
    let test = "beautifyKey › beautifyKey(\"-no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("-no-start"), s("beauty-igno-lead")])?) })();
        expect("toBe", got, Some(s("-No Start")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("_no-start", beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_31() {
    let test = "beautifyKey › beautifyKey(\"_no-start\", beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("_no-start"), s("beauty-igno-lead")])?) })();
        expect("toBe", got, Some(s("_No Start")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(1, beauty-igno-lead)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_32() {
    let test = "beautifyKey › beautifyKey(1, beauty-igno-lead) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(1.0), s("beauty-igno-lead")])?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("text", ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_33() {
    let test = "beautifyKey › beautifyKey(\"text\", ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("text"), s("ol")])?) })();
        expect("toBe", got, Some(s("text")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(0, ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_34() {
    let test = "beautifyKey › beautifyKey(0, ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(0.0), s("ol")])?) })();
        expect("toBe", got, Some(s("1.")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey(1, ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_35() {
    let test = "beautifyKey › beautifyKey(1, ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[n(1.0), s("ol")])?) })();
        expect("toBe", got, Some(s("2.")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// beautifyKey › beautifyKey("user_name", ol)
/// (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)
#[test]
fn beautify_key__utils_beautify_beautify_line_36() {
    let test = "beautifyKey › beautifyKey(\"user_name\", ol) (packages/ui-schema/src/Utils/beautify/beautify.test.ts:46)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("beautify_beautifyKey", &[s("user_name"), s("ol")])?) })();
        expect("toBe", got, Some(s("user_name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual("name", name)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_26() {
    let test = "isEqual › isEqual(\"name\", name) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[s("name"), s("name")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(0, 0)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_1() {
    let test = "isEqual › isEqual(0, 0) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[n(0.0), n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(0, 1)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_2() {
    let test = "isEqual › isEqual(0, 1) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[n(0.0), n(1.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(false, false)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_3() {
    let test = "isEqual › isEqual(false, false) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[V::Bool(false), V::Bool(false)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(false, true)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_4() {
    let test = "isEqual › isEqual(false, true) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[V::Bool(false), V::Bool(true)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(true, true)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_5() {
    let test = "isEqual › isEqual(true, true) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[V::Bool(true), V::Bool(true)])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(true, false)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_6() {
    let test = "isEqual › isEqual(true, false) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[V::Bool(true), V::Bool(false)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(null, null)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_7() {
    let test = "isEqual › isEqual(null, null) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[V::Null, V::Null])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(undefined, undefined)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_8() {
    let test = "isEqual › isEqual(undefined, undefined) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[V::Undef, V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual("name", names)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_9() {
    let test = "isEqual › isEqual(\"name\", names) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[s("name"), s("names")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual("0", 0)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_10() {
    let test = "isEqual › isEqual(\"0\", 0) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[s("0"), n(0.0)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual(0, false)
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_11() {
    let test = "isEqual › isEqual(0, false) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[n(0.0), V::Bool(false)])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual({"$port":"immutable.Map","args":[{"a":"name"}]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_12() {
    let test = "isEqual › isEqual({\"$port\":\"immutable.Map\",\"args\":[{\"a\":\"name\"}]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[port_call("immutable.Map", &[obj(vec![("a", s("name"))])])?, port_call("immutable.Map", &[obj(vec![("a", s("name"))])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual({"$port":"immutable.Map","args":[{"a":"name1"}]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_13() {
    let test = "isEqual › isEqual({\"$port\":\"immutable.Map\",\"args\":[{\"a\":\"name1\"}]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[port_call("immutable.Map", &[obj(vec![("a", s("name1"))])])?, port_call("immutable.Map", &[obj(vec![("a", s("name"))])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual({"$port":"immutable.List","args":[["name"]]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_14() {
    let test = "isEqual › isEqual({\"$port\":\"immutable.List\",\"args\":[[\"name\"]]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[port_call("immutable.List", &[arr(vec![s("name")])])?, port_call("immutable.List", &[arr(vec![s("name")])])?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqual › isEqual({"$port":"immutable.List","args":[["name1"]]}, [object Object])
/// (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)
#[test]
fn is_equal__utils_isequal_isequal_line_15() {
    let test = "isEqual › isEqual({\"$port\":\"immutable.List\",\"args\":[[\"name1\"]]}, [object Object]) (packages/ui-schema/src/Utils/isEqual/isEqual.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("isEqual_isEqual", &[port_call("immutable.List", &[arr(vec![s("name1")])])?, port_call("immutable.List", &[arr(vec![s("name")])])?])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 0)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_26() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 0) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", s("name"))]), obj(vec![("a", s("name"))]), V::Bool(true)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 1)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_1() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 1) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", s("name"))]), obj(vec![("a", s("names"))]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 2)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_2() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 2) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", s("name"))]), obj(vec![("b", s("name"))]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 3)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn create_map__utils_isequalobject_isequalobject_line_26() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 3) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", call("createMap_createMap", &[obj(vec![("c", s("name"))])])?)]), obj(vec![("a", call("createMap_createMap", &[obj(vec![("c", s("name"))])])?)]), V::Bool(true)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 4)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn create_map__utils_isequalobject_isequalobject_line_1() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 4) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", obj(vec![("c", s("name"))]))]), obj(vec![("a", call("createMap_createMap", &[obj(vec![("c", s("name"))])])?)]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 5)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn create_map__utils_isequalobject_isequalobject_line_2() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 5) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", call("createMap_createMap", &[obj(vec![("c", s("name"))])])?)]), obj(vec![("a", obj(vec![("c", s("name"))]))]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 6)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn create_map__utils_isequalobject_isequalobject_line_3() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 6) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", call("createMap_createMap", &[obj(vec![("c", s("name"))])])?)]), obj(vec![("a", call("createMap_createMap", &[obj(vec![("c", s("names"))])])?)]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 7)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn create_map__utils_isequalobject_isequalobject_line_4() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 7) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", call("createMap_createMap", &[obj(vec![("c", s("name"))])])?)]), obj(vec![("a", call("createMap_createMap", &[obj(vec![("b", s("name"))])])?)]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 8)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_3() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 8) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?)]), obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?)]), V::Bool(true)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 9)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_4() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 9) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", arr(vec![s("name")]))]), obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?)]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 10)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_5() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 10) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?)]), obj(vec![("a", arr(vec![s("name")]))]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 11)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_6() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 11) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?)]), obj(vec![("a", port_call("immutable.List", &[arr(vec![s("names")])])?)]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 12)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_7() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 12) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?)]), obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name"), s("street")])])?)]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 13)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_8() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 13) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?), ("b", V::Bool(true))]), obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?), ("b", V::Bool(true))]), V::Bool(true)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// isEqualObject › isEqualObject(undefined, undefined) (row 14)
/// (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)
#[test]
fn is_equal_object__utils_isequalobject_isequalobject_line_9() {
    let test = "isEqualObject › isEqualObject(undefined, undefined) (row 14) (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?), ("b", V::Bool(true))]), obj(vec![("a", port_call("immutable.List", &[arr(vec![s("name")])])?), ("b", V::Bool(false))]), V::Bool(false)]);
        let l_prevProps: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_nextProps: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expectedValid: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(call("isEqualObject_isEqualObject", &[l_prevProps.clone(), l_nextProps.clone()])?) })();
        expect("toBe", got, Some(l_expectedValid.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName({"$port":"immutable.List","args":[[]]}, __root)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_42() {
    let test = "keysToName › keysToName({\"$port\":\"immutable.List\",\"args\":[[]]}, __root) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[port_call("immutable.List", &[arr(vec![])])?])?) })();
        expect("toBe", got, Some(s("__root")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName({"$port":"immutable.List","args":[["profile"]]}, profile)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_1() {
    let test = "keysToName › keysToName({\"$port\":\"immutable.List\",\"args\":[[\"profile\"]]}, profile) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[port_call("immutable.List", &[arr(vec![s("profile")])])?])?) })();
        expect("toBe", got, Some(s("profile")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName(["profile"], profile)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_2() {
    let test = "keysToName › keysToName([\"profile\"], profile) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[arr(vec![s("profile")])])?) })();
        expect("toBe", got, Some(s("profile")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName({"$port":"immutable.List","args":[["profile",0]]}, profile[0])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_3() {
    let test = "keysToName › keysToName({\"$port\":\"immutable.List\",\"args\":[[\"profile\",0]]}, profile[0]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[port_call("immutable.List", &[arr(vec![s("profile"), n(0.0)])])?])?) })();
        expect("toBe", got, Some(s("profile[0]")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName(["profile",0], profile[0])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_4() {
    let test = "keysToName › keysToName([\"profile\",0], profile[0]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[arr(vec![s("profile"), n(0.0)])])?) })();
        expect("toBe", got, Some(s("profile[0]")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName(["profile","address","street"], profile[address][street])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_5() {
    let test = "keysToName › keysToName([\"profile\",\"address\",\"street\"], profile[address][street]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[arr(vec![s("profile"), s("address"), s("street")])])?) })();
        expect("toBe", got, Some(s("profile[address][street]")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName(["xz_[]"], xz_%5B%5D)
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_6() {
    let test = "keysToName › keysToName([\"xz_[]\"], xz_%5B%5D) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[arr(vec![s("xz_[]")])])?) })();
        expect("toBe", got, Some(s("xz_%5B%5D")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// keysToName › keysToName(["abc","xz_[]"], abc[xz_%5B%5D])
/// (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)
#[test]
fn keys_to_name__utils_keystoname_keystoname_line_7() {
    let test = "keysToName › keysToName([\"abc\",\"xz_[]\"], abc[xz_%5B%5D]) (packages/ui-schema/src/Utils/keysToName/keysToName.test.ts:42)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("keysToName_keysToName", &[arr(vec![s("abc"), s("xz_[]")])])?) })();
        expect("toBe", got, Some(s("abc[xz_%5B%5D]")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › type
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:27)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_27() {
    let test = "mergeSchema › type (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:27)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("string"))])])?, call("createMap_createOrderedMap", &[obj(vec![("type", s("number"))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "get", &[s("type")], false)?) })();
        expect("toEqual", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › format
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:31)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_31() {
    let test = "mergeSchema › format (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:31)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("format", s("email"))])])?, call("createMap_createOrderedMap", &[obj(vec![("format", s("text"))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "get", &[s("format")], false)?) })();
        expect("toEqual", got, Some(s("text")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › properties 1
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:44)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_44() {
    let test = "mergeSchema › properties 1 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:44)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?, call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("name", obj(vec![("type", s("string"))]))])])?, "equals", &[method_of(&l_merged.clone(), "get", &[s("properties")], false)?], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › properties 2
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:61)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_61() {
    let test = "mergeSchema › properties 2 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:61)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("name", obj(vec![("type", s("string"))]))])])?, "equals", &[method_of(&l_merged.clone(), "get", &[s("properties")], false)?], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › properties 3
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:86)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_86() {
    let test = "mergeSchema › properties 3 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:86)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("maxLength", n(20.0))]))]))])])?, call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("maxLength", n(25.0)), ("format", s("email"))]))]))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("name", obj(vec![("type", s("string")), ("maxLength", n(25.0)), ("format", s("email"))]))])])?, "equals", &[method_of(&l_merged.clone(), "get", &[s("properties")], false)?], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › required 1
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:101)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_101() {
    let test = "mergeSchema › required 1 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:101)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("required", arr(vec![s("name")]))])])?, call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("required", arr(vec![s("name")]))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › required 2
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:113)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_113() {
    let test = "mergeSchema › required 2 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:113)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object"))])])?, call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("required", arr(vec![s("name")]))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("required", arr(vec![s("name")]))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › required 3
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:126)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_126() {
    let test = "mergeSchema › required 3 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:126)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("required", arr(vec![s("email")]))])])?, call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("required", arr(vec![s("name")]))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("required", arr(vec![s("email"), s("name")]))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › widget
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:137)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_137() {
    let test = "mergeSchema › widget (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:137)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("widget", s("SimpleList"))])])?, call("createMap_createOrderedMap", &[obj(vec![("widget", s("GenericList"))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("widget", s("GenericList"))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › enum 1
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:147)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_147() {
    let test = "mergeSchema › enum 1 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:147)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("enum", arr(vec![s("demo")]))])])?, call("createMap_createOrderedMap", &[obj(vec![("enum", arr(vec![s("muster")]))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("enum", arr(vec![s("demo"), s("muster")]))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › enum 2
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:155)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_155() {
    let test = "mergeSchema › enum 2 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:155)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("enum", arr(vec![s("demo")]))])])?, call("createMap_createOrderedMap", &[obj(vec![])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("enum", arr(vec![s("demo")]))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › const 1
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:165)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_165() {
    let test = "mergeSchema › const 1 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:165)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("const", s("demo"))])])?, call("createMap_createOrderedMap", &[obj(vec![("const", s("muster"))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("const", s("muster"))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › const 2
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:173)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_173() {
    let test = "mergeSchema › const 2 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("const", s("demo"))])])?, call("createMap_createOrderedMap", &[obj(vec![])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("const", s("demo"))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// mergeSchema › not
/// (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:185)
#[test]
fn create_ordered_map__utils_mergeschema_mergeschema_line_185() {
    let test = "mergeSchema › not (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.test.ts:185)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("mergeSchema_mergeSchema", &[call("createMap_createOrderedMap", &[obj(vec![("not", obj(vec![]))])])?, call("createMap_createOrderedMap", &[obj(vec![("not", obj(vec![("type", s("string"))]))])])?])?;
        let got: R = (|| -> R { Ok(method_of(&call("createMap_createOrderedMap", &[obj(vec![("not", obj(vec![("type", s("string"))]))])])?, "equals", &[l_merged.clone()], false)?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// moveItem › moveItem({"equals":{"$fn":"lambda","at":"packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:7","source":"() => 'no-list'","term":{"lambda":[],"body":{"v":"no-list"}}}}, 1, 0)
/// (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)
#[test]
fn move_item__utils_moveitem_moveitem_line_16() {
    let test = "moveItem › moveItem({\"equals\":{\"$fn\":\"lambda\",\"at\":\"packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:7\",\"source\":\"() => 'no-list'\",\"term\":{\"lambda\":[],\"body\":{\"v\":\"no-list\"}}}}, 1, 0) (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(method_of(&call("moveItem_moveItem", &[obj(vec![("equals", { lambda(move |args: &[V]| -> R { Ok(s("no-list")) }) })]), n(1.0), n(0.0)])?, "equals", &[s("")], false)?) })();
        expect("toBe", got, Some(s("no-list")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// moveItem › moveItem({"$port":"immutable.List","args":[["a","b"]]}, 1, 0)
/// (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)
#[test]
fn move_item__utils_moveitem_moveitem_line_1() {
    let test = "moveItem › moveItem({\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]}, 1, 0) (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(method_of(&call("moveItem_moveItem", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, n(1.0), n(0.0)])?, "equals", &[port_call("immutable.List", &[arr(vec![s("b"), s("a")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// moveItem › moveItem({"$port":"immutable.List","args":[["b","a"]]}, 0, 1)
/// (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)
#[test]
fn move_item__utils_moveitem_moveitem_line_2() {
    let test = "moveItem › moveItem({\"$port\":\"immutable.List\",\"args\":[[\"b\",\"a\"]]}, 0, 1) (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(method_of(&call("moveItem_moveItem", &[port_call("immutable.List", &[arr(vec![s("b"), s("a")])])?, n(0.0), n(1.0)])?, "equals", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// moveItem › moveItem({"$port":"immutable.List","args":[["a","b"]]}, 1, 0)
/// (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)
#[test]
fn move_item__utils_moveitem_moveitem_line_3() {
    let test = "moveItem › moveItem({\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]}, 1, 0) (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(method_of(&call("moveItem_moveItem", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, n(1.0), n(0.0)])?, "equals", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// moveItem › moveItem({"$port":"immutable.List","args":[["a","b"]]}, 2, 0)
/// (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)
#[test]
fn move_item__utils_moveitem_moveitem_line_4() {
    let test = "moveItem › moveItem({\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]}, 2, 0) (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(method_of(&call("moveItem_moveItem", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, n(2.0), n(0.0)])?, "equals", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// moveItem › moveItem({"$port":"immutable.List","args":[["a","b"]]}, 0, 2)
/// (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)
#[test]
fn move_item__utils_moveitem_moveitem_line_5() {
    let test = "moveItem › moveItem({\"$port\":\"immutable.List\",\"args\":[[\"a\",\"b\"]]}, 0, 2) (packages/ui-schema/src/Utils/moveItem/moveItem.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(method_of(&call("moveItem_moveItem", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?, n(0.0), n(2.0)])?, "equals", &[port_call("immutable.List", &[arr(vec![s("a"), s("b")])])?], false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// createMap › createMap plain
/// (packages/ui-schema/src/createMap/createMap.test.ts:8)
#[test]
fn create_map__createmap_createmap_line_8() {
    let test = "createMap › createMap plain (packages/ui-schema/src/createMap/createMap.test.ts:8)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_map: V = call("createMap_createMap", &[obj(vec![])])?;
        let got: R = (|| -> R { Ok({ let t = port_call("immutable.Map.isMap", &[l_map.clone()])?; if rt::truthy(&t) { op("!", &[port_call("immutable.OrderedMap.isOrderedMap", &[l_map.clone()])?])? } else { t } }) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// createMap › createMap nested
/// (packages/ui-schema/src/createMap/createMap.test.ts:16)
#[test]
fn create_map__createmap_createmap_line_16() {
    let test = "createMap › createMap nested (packages/ui-schema/src/createMap/createMap.test.ts:16)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_map: V = call("createMap_createMap", &[obj(vec![("list", arr(vec![])), ("map", obj(vec![]))])])?;
        let got: R = (|| -> R { Ok({ let t = port_call("immutable.Map.isMap", &[method_of(&l_map.clone(), "get", &[s("map")], false)?])?; if rt::truthy(&t) { op("!", &[port_call("immutable.OrderedMap.isOrderedMap", &[method_of(&l_map.clone(), "get", &[s("map")], false)?])?])? } else { t } }) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// createMap › createMap nested
/// (packages/ui-schema/src/createMap/createMap.test.ts:17)
#[test]
fn create_map__createmap_createmap_line_17() {
    let test = "createMap › createMap nested (packages/ui-schema/src/createMap/createMap.test.ts:17)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_map: V = call("createMap_createMap", &[obj(vec![("list", arr(vec![])), ("map", obj(vec![]))])])?;
        let got: R = (|| -> R { Ok(port_call("immutable.List.isList", &[method_of(&l_map.clone(), "get", &[s("list")], false)?])?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// createOrderedMap › createOrderedMap plain
/// (packages/ui-schema/src/createMap/createMap.test.ts:24)
#[test]
fn create_ordered_map__createmap_createmap_line_24() {
    let test = "createOrderedMap › createOrderedMap plain (packages/ui-schema/src/createMap/createMap.test.ts:24)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_map: V = call("createMap_createOrderedMap", &[obj(vec![])])?;
        let got: R = (|| -> R { Ok({ let t = port_call("immutable.Map.isMap", &[l_map.clone()])?; if rt::truthy(&t) { port_call("immutable.OrderedMap.isOrderedMap", &[l_map.clone()])? } else { t } }) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// createOrderedMap › createOrderedMap nested
/// (packages/ui-schema/src/createMap/createMap.test.ts:32)
#[test]
fn create_ordered_map__createmap_createmap_line_32() {
    let test = "createOrderedMap › createOrderedMap nested (packages/ui-schema/src/createMap/createMap.test.ts:32)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_map: V = call("createMap_createOrderedMap", &[obj(vec![("list", arr(vec![])), ("map", obj(vec![]))])])?;
        let got: R = (|| -> R { Ok({ let t = port_call("immutable.Map.isMap", &[method_of(&l_map.clone(), "get", &[s("map")], false)?])?; if rt::truthy(&t) { port_call("immutable.OrderedMap.isOrderedMap", &[method_of(&l_map.clone(), "get", &[s("map")], false)?])? } else { t } }) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// createOrderedMap › createOrderedMap nested
/// (packages/ui-schema/src/createMap/createMap.test.ts:33)
#[test]
fn create_ordered_map__createmap_createmap_line_33() {
    let test = "createOrderedMap › createOrderedMap nested (packages/ui-schema/src/createMap/createMap.test.ts:33)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_map: V = call("createMap_createOrderedMap", &[obj(vec![("list", arr(vec![])), ("map", obj(vec![]))])])?;
        let got: R = (|| -> R { Ok(port_call("immutable.List.isList", &[method_of(&l_map.clone(), "get", &[s("list")], false)?])?) })();
        expect("toEqual", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse basic properties with default additionalProperties
/// (packages/ui-schema/src/getFields/getFields.test.ts:24)
#[test]
fn from_js_ordered__getfields_getfields_line_24() {
    let test = "getFields › Object Schemas › should parse basic properties with default additionalProperties (packages/ui-schema/src/getFields/getFields.test.ts:24)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.Map.isMap", &[get_key(&l_fields.clone(), &s("properties"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse basic properties with default additionalProperties
/// (packages/ui-schema/src/getFields/getFields.test.ts:25)
#[test]
fn from_js_ordered__getfields_getfields_line_25() {
    let test = "getFields › Object Schemas › should parse basic properties with default additionalProperties (packages/ui-schema/src/getFields/getFields.test.ts:25)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("properties"), false)?, "getIn", &[arr(vec![s("name"), s("type")])], true)?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse basic properties with default additionalProperties
/// (packages/ui-schema/src/getFields/getFields.test.ts:26)
#[test]
fn from_js_ordered__getfields_getfields_line_26() {
    let test = "getFields › Object Schemas › should parse basic properties with default additionalProperties (packages/ui-schema/src/getFields/getFields.test.ts:26)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalProperties"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse basic properties with default additionalProperties
/// (packages/ui-schema/src/getFields/getFields.test.ts:27)
#[test]
fn from_js_ordered__getfields_getfields_line_27() {
    let test = "getFields › Object Schemas › should parse basic properties with default additionalProperties (packages/ui-schema/src/getFields/getFields.test.ts:27)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalPropertiesSchema"), false)?) })();
        expect("toBeUndefined", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse properties with additionalProperties: false
/// (packages/ui-schema/src/getFields/getFields.test.ts:37)
#[test]
fn from_js_ordered__getfields_getfields_line_37() {
    let test = "getFields › Object Schemas › should parse properties with additionalProperties: false (packages/ui-schema/src/getFields/getFields.test.ts:37)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("additionalProperties", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalProperties"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse properties with additionalProperties as a schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:47)
#[test]
fn from_js_ordered__getfields_getfields_line_47() {
    let test = "getFields › Object Schemas › should parse properties with additionalProperties as a schema (packages/ui-schema/src/getFields/getFields.test.ts:47)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalProperties"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse properties with additionalProperties as a schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:48)
#[test]
fn from_js_ordered__getfields_getfields_line_48() {
    let test = "getFields › Object Schemas › should parse properties with additionalProperties as a schema (packages/ui-schema/src/getFields/getFields.test.ts:48)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.Map.isMap", &[get_key(&l_fields.clone(), &s("additionalPropertiesSchema"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse properties with additionalProperties as a schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:49)
#[test]
fn from_js_ordered__getfields_getfields_line_49() {
    let test = "getFields › Object Schemas › should parse properties with additionalProperties as a schema (packages/ui-schema/src/getFields/getFields.test.ts:49)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("additionalPropertiesSchema"), false)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse patternProperties and propertyNames
/// (packages/ui-schema/src/getFields/getFields.test.ts:63)
#[test]
fn from_js_ordered__getfields_getfields_line_63() {
    let test = "getFields › Object Schemas › should parse patternProperties and propertyNames (packages/ui-schema/src/getFields/getFields.test.ts:63)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))])), ("propertyNames", obj(vec![("pattern", s("^[A-Za-z_][A-Za-z0-9_]*$"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.Map.isMap", &[get_key(&l_fields.clone(), &s("patternProperties"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse patternProperties and propertyNames
/// (packages/ui-schema/src/getFields/getFields.test.ts:64)
#[test]
fn from_js_ordered__getfields_getfields_line_64() {
    let test = "getFields › Object Schemas › should parse patternProperties and propertyNames (packages/ui-schema/src/getFields/getFields.test.ts:64)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))])), ("propertyNames", obj(vec![("pattern", s("^[A-Za-z_][A-Za-z0-9_]*$"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("patternProperties"), false)?, "getIn", &[arr(vec![s("^S_"), s("type")])], true)?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse patternProperties and propertyNames
/// (packages/ui-schema/src/getFields/getFields.test.ts:65)
#[test]
fn from_js_ordered__getfields_getfields_line_65() {
    let test = "getFields › Object Schemas › should parse patternProperties and propertyNames (packages/ui-schema/src/getFields/getFields.test.ts:65)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))])), ("propertyNames", obj(vec![("pattern", s("^[A-Za-z_][A-Za-z0-9_]*$"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.Map.isMap", &[get_key(&l_fields.clone(), &s("propertyNames"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Object Schemas › should parse patternProperties and propertyNames
/// (packages/ui-schema/src/getFields/getFields.test.ts:66)
#[test]
fn from_js_ordered__getfields_getfields_line_66() {
    let test = "getFields › Object Schemas › should parse patternProperties and propertyNames (packages/ui-schema/src/getFields/getFields.test.ts:66)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("type", s("string"))]))])), ("propertyNames", obj(vec![("pattern", s("^[A-Za-z_][A-Za-z0-9_]*$"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("propertyNames"), false)?, "get", &[s("pattern")], true)?) })();
        expect("toBe", got, Some(s("^[A-Za-z_][A-Za-z0-9_]*$")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+)
/// (packages/ui-schema/src/getFields/getFields.test.ts:79)
#[test]
fn from_js_ordered__getfields_getfields_line_79() {
    let test = "getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+) (packages/ui-schema/src/getFields/getFields.test.ts:79)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.List.isList", &[get_key(&l_fields.clone(), &s("prefixItems"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+)
/// (packages/ui-schema/src/getFields/getFields.test.ts:80)
#[test]
fn from_js_ordered__getfields_getfields_line_80() {
    let test = "getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+) (packages/ui-schema/src/getFields/getFields.test.ts:80)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_fields.clone(), &s("prefixItems"), false)?, &s("size"), true)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+)
/// (packages/ui-schema/src/getFields/getFields.test.ts:81)
#[test]
fn from_js_ordered__getfields_getfields_line_81() {
    let test = "getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+) (packages/ui-schema/src/getFields/getFields.test.ts:81)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("prefixItems"), false)?, "getIn", &[arr(vec![n(0.0), s("type")])], true)?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+)
/// (packages/ui-schema/src/getFields/getFields.test.ts:82)
#[test]
fn from_js_ordered__getfields_getfields_line_82() {
    let test = "getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+) (packages/ui-schema/src/getFields/getFields.test.ts:82)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.Map.isMap", &[get_key(&l_fields.clone(), &s("items"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+)
/// (packages/ui-schema/src/getFields/getFields.test.ts:83)
#[test]
fn from_js_ordered__getfields_getfields_line_83() {
    let test = "getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+) (packages/ui-schema/src/getFields/getFields.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("items"), false)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("boolean")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+)
/// (packages/ui-schema/src/getFields/getFields.test.ts:84)
#[test]
fn from_js_ordered__getfields_getfields_line_84() {
    let test = "getFields › Array Schemas › should parse prefixItems and items for additional items (Draft 2019-09+) (packages/ui-schema/src/getFields/getFields.test.ts:84)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalItems"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems with no additional items (items: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:94)
#[test]
fn from_js_ordered__getfields_getfields_line_94() {
    let test = "getFields › Array Schemas › should parse prefixItems with no additional items (items: false) (packages/ui-schema/src/getFields/getFields.test.ts:94)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.List.isList", &[get_key(&l_fields.clone(), &s("prefixItems"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems with no additional items (items: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:95)
#[test]
fn from_js_ordered__getfields_getfields_line_95() {
    let test = "getFields › Array Schemas › should parse prefixItems with no additional items (items: false) (packages/ui-schema/src/getFields/getFields.test.ts:95)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_fields.clone(), &s("prefixItems"), false)?, &s("size"), true)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems with no additional items (items: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:96)
#[test]
fn from_js_ordered__getfields_getfields_line_96() {
    let test = "getFields › Array Schemas › should parse prefixItems with no additional items (items: false) (packages/ui-schema/src/getFields/getFields.test.ts:96)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("items"), false)?) })();
        expect("toBeUndefined", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse prefixItems with no additional items (items: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:97)
#[test]
fn from_js_ordered__getfields_getfields_line_97() {
    let test = "getFields › Array Schemas › should parse prefixItems with no additional items (items: false) (packages/ui-schema/src/getFields/getFields.test.ts:97)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))])])), ("items", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalItems"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:108)
#[test]
fn from_js_ordered__getfields_getfields_line_108() {
    let test = "getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:108)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("additionalItems", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.List.isList", &[get_key(&l_fields.clone(), &s("prefixItems"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:109)
#[test]
fn from_js_ordered__getfields_getfields_line_109() {
    let test = "getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:109)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("additionalItems", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_fields.clone(), &s("prefixItems"), false)?, &s("size"), true)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:110)
#[test]
fn from_js_ordered__getfields_getfields_line_110() {
    let test = "getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:110)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("additionalItems", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("prefixItems"), false)?, "getIn", &[arr(vec![n(1.0), s("type")])], true)?) })();
        expect("toBe", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:111)
#[test]
fn from_js_ordered__getfields_getfields_line_111() {
    let test = "getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:111)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("additionalItems", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.Map.isMap", &[get_key(&l_fields.clone(), &s("items"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:112)
#[test]
fn from_js_ordered__getfields_getfields_line_112() {
    let test = "getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:112)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("additionalItems", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("items"), false)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("boolean")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:113)
#[test]
fn from_js_ordered__getfields_getfields_line_113() {
    let test = "getFields › Array Schemas › should parse tuple-style items and additionalItems as a schema (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:113)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number"))])])), ("additionalItems", obj(vec![("type", s("boolean"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalItems"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:123)
#[test]
fn from_js_ordered__getfields_getfields_line_123() {
    let test = "getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false) (packages/ui-schema/src/getFields/getFields.test.ts:123)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.List.isList", &[get_key(&l_fields.clone(), &s("prefixItems"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:124)
#[test]
fn from_js_ordered__getfields_getfields_line_124() {
    let test = "getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false) (packages/ui-schema/src/getFields/getFields.test.ts:124)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&get_key(&l_fields.clone(), &s("prefixItems"), false)?, &s("size"), true)?) })();
        expect("toBe", got, Some(n(1.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:125)
#[test]
fn from_js_ordered__getfields_getfields_line_125() {
    let test = "getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false) (packages/ui-schema/src/getFields/getFields.test.ts:125)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("items"), false)?) })();
        expect("toBeUndefined", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false)
/// (packages/ui-schema/src/getFields/getFields.test.ts:126)
#[test]
fn from_js_ordered__getfields_getfields_line_126() {
    let test = "getFields › Array Schemas › should parse tuple-style items with no additional items (additionalItems: false) (packages/ui-schema/src/getFields/getFields.test.ts:126)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))])])), ("additionalItems", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalItems"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse items: false as an array with no items allowed (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:135)
#[test]
fn from_js_ordered__getfields_getfields_line_135() {
    let test = "getFields › Array Schemas › should parse items: false as an array with no items allowed (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:135)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("prefixItems"), false)?) })();
        expect("toBeUndefined", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse items: false as an array with no items allowed (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:136)
#[test]
fn from_js_ordered__getfields_getfields_line_136() {
    let test = "getFields › Array Schemas › should parse items: false as an array with no items allowed (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:136)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("items"), false)?) })();
        expect("toBeUndefined", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse items: false as an array with no items allowed (Draft-07)
/// (packages/ui-schema/src/getFields/getFields.test.ts:137)
#[test]
fn from_js_ordered__getfields_getfields_line_137() {
    let test = "getFields › Array Schemas › should parse items: false as an array with no items allowed (Draft-07) (packages/ui-schema/src/getFields/getFields.test.ts:137)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", V::Bool(false))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalItems"), false)?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse homogeneous items as a single schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:147)
#[test]
fn from_js_ordered__getfields_getfields_line_147() {
    let test = "getFields › Array Schemas › should parse homogeneous items as a single schema (packages/ui-schema/src/getFields/getFields.test.ts:147)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("string"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("prefixItems"), false)?) })();
        expect("toBeUndefined", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse homogeneous items as a single schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:148)
#[test]
fn from_js_ordered__getfields_getfields_line_148() {
    let test = "getFields › Array Schemas › should parse homogeneous items as a single schema (packages/ui-schema/src/getFields/getFields.test.ts:148)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("string"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(port_call("immutable.Map.isMap", &[get_key(&l_fields.clone(), &s("items"), false)?])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse homogeneous items as a single schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:149)
#[test]
fn from_js_ordered__getfields_getfields_line_149() {
    let test = "getFields › Array Schemas › should parse homogeneous items as a single schema (packages/ui-schema/src/getFields/getFields.test.ts:149)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("string"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_fields.clone(), &s("items"), false)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › Array Schemas › should parse homogeneous items as a single schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:150)
#[test]
fn from_js_ordered__getfields_getfields_line_150() {
    let test = "getFields › Array Schemas › should parse homogeneous items as a single schema (packages/ui-schema/src/getFields/getFields.test.ts:150)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("string"))]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let got: R = (|| -> R { Ok(get_key(&l_fields.clone(), &s("additionalItems"), false)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should normalize a basic object schema, resolving refs in properties
/// (packages/ui-schema/src/getFields/getFields.test.ts:179)
#[test]
fn from_js_ordered__getfields_getfields_line_179() {
    let test = "getFields › getStaticSchema method › should normalize a basic object schema, resolving refs in properties (packages/ui-schema/src/getFields/getFields.test.ts:179)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("$ref", s("#/definitions/name"))])), ("email", obj(vec![("type", s("string")), ("format", s("email"))]))]))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("title", s("From Ref")), ("type", s("string"))])), ("email", obj(vec![("type", s("string")), ("format", s("email"))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should normalize a Draft-07 tuple array to a Draft-2019-09 schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:200)
#[test]
fn from_js_ordered__getfields_getfields_line_200() {
    let test = "getFields › getStaticSchema method › should normalize a Draft-07 tuple array to a Draft-2019-09 schema (packages/ui-schema/src/getFields/getFields.test.ts:200)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("$ref", s("#/definitions/age"))])])), ("additionalItems", obj(vec![("type", s("boolean"))]))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number")), ("minimum", n(0.0))])])), ("items", obj(vec![("type", s("boolean"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should handle items: false correctly
/// (packages/ui-schema/src/getFields/getFields.test.ts:216)
#[test]
fn from_js_ordered__getfields_getfields_line_216() {
    let test = "getFields › getStaticSchema method › should handle items: false correctly (packages/ui-schema/src/getFields/getFields.test.ts:216)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", V::Bool(false))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", V::Bool(false))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should handle a modern array schema with prefixItems and items
/// (packages/ui-schema/src/getFields/getFields.test.ts:232)
#[test]
fn from_js_ordered__getfields_getfields_line_232() {
    let test = "getFields › getStaticSchema method › should handle a modern array schema with prefixItems and items (packages/ui-schema/src/getFields/getFields.test.ts:232)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("$ref", s("#/definitions/age"))])])), ("items", obj(vec![("$ref", s("#/definitions/name"))]))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string"))]), obj(vec![("type", s("number")), ("minimum", n(0.0))])])), ("items", obj(vec![("title", s("From Ref")), ("type", s("string"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should correctly handle additionalProperties and patternProperties with refs
/// (packages/ui-schema/src/getFields/getFields.test.ts:251)
#[test]
fn from_js_ordered__getfields_getfields_line_251() {
    let test = "getFields › getStaticSchema method › should correctly handle additionalProperties and patternProperties with refs (packages/ui-schema/src/getFields/getFields.test.ts:251)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("$ref", s("#/definitions/name"))]))])), ("additionalProperties", obj(vec![("$ref", s("#/definitions/age"))]))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("patternProperties", obj(vec![("^S_", obj(vec![("title", s("From Ref")), ("type", s("string"))]))])), ("additionalProperties", obj(vec![("type", s("number")), ("minimum", n(0.0))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should preserve a simple propertyNames schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:268)
#[test]
fn from_js_ordered__getfields_getfields_line_268() {
    let test = "getFields › getStaticSchema method › should preserve a simple propertyNames schema (packages/ui-schema/src/getFields/getFields.test.ts:268)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^[A-Za-z_]+$"))]))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("propertyNames", obj(vec![("pattern", s("^[A-Za-z_]+$"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should resolve refs within propertyNames
/// (packages/ui-schema/src/getFields/getFields.test.ts:282)
#[test]
fn from_js_ordered__getfields_getfields_line_282() {
    let test = "getFields › getStaticSchema method › should resolve refs within propertyNames (packages/ui-schema/src/getFields/getFields.test.ts:282)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("propertyNames", obj(vec![("$ref", s("#/definitions/propNameSchema"))]))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("propertyNames", obj(vec![("type", s("string")), ("minLength", n(3.0))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should handle additionalProperties: false
/// (packages/ui-schema/src/getFields/getFields.test.ts:297)
#[test]
fn from_js_ordered__getfields_getfields_line_297() {
    let test = "getFields › getStaticSchema method › should handle additionalProperties: false (packages/ui-schema/src/getFields/getFields.test.ts:297)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("additionalProperties", V::Bool(false))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("additionalProperties", V::Bool(false))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should remove keywords for empty or default static children
/// (packages/ui-schema/src/getFields/getFields.test.ts:313)
#[test]
fn from_js_ordered__getfields_getfields_line_313() {
    let test = "getFields › getStaticSchema method › should remove keywords for empty or default static children (packages/ui-schema/src/getFields/getFields.test.ts:313)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![])), ("additionalProperties", V::Bool(true))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticSchema method › should handle a schema with no children keywords
/// (packages/ui-schema/src/getFields/getFields.test.ts:325)
#[test]
fn from_js_ordered__getfields_getfields_line_325() {
    let test = "getFields › getStaticSchema method › should handle a schema with no children keywords (packages/ui-schema/src/getFields/getFields.test.ts:325)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_resource: V = obj(vec![("findRef", { lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("type", s("string"))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/age")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("number")), ("minimum", n(0.0))])])?) }) })]) } else { (if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/propNameSchema")])?) { obj(vec![("value", { let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(3.0))])])?) }) })]) } else { V::Undef }) }) })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("string")), ("minLength", n(5.0))])])?;
        let l_staticSchema: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticSchema", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&l_staticSchema.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("minLength", n(5.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties for an object schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:342)
#[test]
fn from_js_ordered__getfields_getfields_line_342() {
    let test = "getFields › getStaticChildren method › should return properties for an object schema (packages/ui-schema/src/getFields/getFields.test.ts:342)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("title", s("Name"))]))])), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("properties")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties for an object schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:343)
#[test]
fn from_js_ordered__getfields_getfields_line_343() {
    let test = "getFields › getStaticChildren method › should return properties for an object schema (packages/ui-schema/src/getFields/getFields.test.ts:343)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("title", s("Name"))]))])), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("additional"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties for an object schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:344)
#[test]
fn from_js_ordered__getfields_getfields_line_344() {
    let test = "getFields › getStaticChildren method › should return properties for an object schema (packages/ui-schema/src/getFields/getFields.test.ts:344)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("title", s("Name"))]))])), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("schema"), true)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties for an object schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:345)
#[test]
fn from_js_ordered__getfields_getfields_line_345() {
    let test = "getFields › getStaticChildren method › should return properties for an object schema (packages/ui-schema/src/getFields/getFields.test.ts:345)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("title", s("Name"))]))])), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("children"), true)?, "toJS", &[], true)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("name", obj(vec![("type", s("string")), ("title", s("Name"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return items for an array schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:360)
#[test]
fn from_js_ordered__getfields_getfields_line_360() {
    let test = "getFields › getStaticChildren method › should return items for an array schema (packages/ui-schema/src/getFields/getFields.test.ts:360)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string")), ("title", s("First"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("items")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return items for an array schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:361)
#[test]
fn from_js_ordered__getfields_getfields_line_361() {
    let test = "getFields › getStaticChildren method › should return items for an array schema (packages/ui-schema/src/getFields/getFields.test.ts:361)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string")), ("title", s("First"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("additional"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return items for an array schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:362)
#[test]
fn from_js_ordered__getfields_getfields_line_362() {
    let test = "getFields › getStaticChildren method › should return items for an array schema (packages/ui-schema/src/getFields/getFields.test.ts:362)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string")), ("title", s("First"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("schema"), true)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("boolean")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return items for an array schema
/// (packages/ui-schema/src/getFields/getFields.test.ts:363)
#[test]
fn from_js_ordered__getfields_getfields_line_363() {
    let test = "getFields › getStaticChildren method › should return items for an array schema (packages/ui-schema/src/getFields/getFields.test.ts:363)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("prefixItems", arr(vec![obj(vec![("type", s("string")), ("title", s("First"))])])), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("children"), true)?, "getIn", &[arr(vec![n(0.0), s("title")])], true)?) })();
        expect("toBe", got, Some(s("First")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only additionalProperties is defined
/// (packages/ui-schema/src/getFields/getFields.test.ts:372)
#[test]
fn from_js_ordered__getfields_getfields_line_372() {
    let test = "getFields › getStaticChildren method › should return null for children when only additionalProperties is defined (packages/ui-schema/src/getFields/getFields.test.ts:372)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("properties")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only additionalProperties is defined
/// (packages/ui-schema/src/getFields/getFields.test.ts:373)
#[test]
fn from_js_ordered__getfields_getfields_line_373() {
    let test = "getFields › getStaticChildren method › should return null for children when only additionalProperties is defined (packages/ui-schema/src/getFields/getFields.test.ts:373)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("additional"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only additionalProperties is defined
/// (packages/ui-schema/src/getFields/getFields.test.ts:374)
#[test]
fn from_js_ordered__getfields_getfields_line_374() {
    let test = "getFields › getStaticChildren method › should return null for children when only additionalProperties is defined (packages/ui-schema/src/getFields/getFields.test.ts:374)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("schema"), true)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only additionalProperties is defined
/// (packages/ui-schema/src/getFields/getFields.test.ts:375)
#[test]
fn from_js_ordered__getfields_getfields_line_375() {
    let test = "getFields › getStaticChildren method › should return null for children when only additionalProperties is defined (packages/ui-schema/src/getFields/getFields.test.ts:375)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("additionalProperties", obj(vec![("type", s("number"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("children"), true)?) })();
        expect("toBeNull", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems)
/// (packages/ui-schema/src/getFields/getFields.test.ts:384)
#[test]
fn from_js_ordered__getfields_getfields_line_384() {
    let test = "getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems) (packages/ui-schema/src/getFields/getFields.test.ts:384)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("items")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems)
/// (packages/ui-schema/src/getFields/getFields.test.ts:385)
#[test]
fn from_js_ordered__getfields_getfields_line_385() {
    let test = "getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems) (packages/ui-schema/src/getFields/getFields.test.ts:385)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("additional"), true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems)
/// (packages/ui-schema/src/getFields/getFields.test.ts:386)
#[test]
fn from_js_ordered__getfields_getfields_line_386() {
    let test = "getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems) (packages/ui-schema/src/getFields/getFields.test.ts:386)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("schema"), true)?, "get", &[s("type")], true)?) })();
        expect("toBe", got, Some(s("boolean")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems)
/// (packages/ui-schema/src/getFields/getFields.test.ts:387)
#[test]
fn from_js_ordered__getfields_getfields_line_387() {
    let test = "getFields › getStaticChildren method › should return null for children when only items is defined (no prefixItems) (packages/ui-schema/src/getFields/getFields.test.ts:387)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("boolean"))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("children"), true)?) })();
        expect("toBeNull", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should respect the "prefer" argument
/// (packages/ui-schema/src/getFields/getFields.test.ts:400)
#[test]
fn from_js_ordered__getfields_getfields_line_400() {
    let test = "getFields › getStaticChildren method › should respect the \"prefer\" argument (packages/ui-schema/src/getFields/getFields.test.ts:400)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("prefixItems", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let l_propsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("properties")], false)?;
        let l_itemsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("items")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_propsChildren.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("properties")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should respect the "prefer" argument
/// (packages/ui-schema/src/getFields/getFields.test.ts:401)
#[test]
fn from_js_ordered__getfields_getfields_line_401() {
    let test = "getFields › getStaticChildren method › should respect the \"prefer\" argument (packages/ui-schema/src/getFields/getFields.test.ts:401)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("prefixItems", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let l_propsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("properties")], false)?;
        let l_itemsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("items")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_itemsChildren.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("items")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should respect the "prefer" argument
/// (packages/ui-schema/src/getFields/getFields.test.ts:402)
#[test]
fn from_js_ordered__getfields_getfields_line_402() {
    let test = "getFields › getStaticChildren method › should respect the \"prefer\" argument (packages/ui-schema/src/getFields/getFields.test.ts:402)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("prefixItems", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let l_propsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("properties")], false)?;
        let l_itemsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("items")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_propsChildren.clone(), &s("children"), true)?, "getIn", &[arr(vec![s("name"), s("type")])], true)?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should respect the "prefer" argument
/// (packages/ui-schema/src/getFields/getFields.test.ts:403)
#[test]
fn from_js_ordered__getfields_getfields_line_403() {
    let test = "getFields › getStaticChildren method › should respect the \"prefer\" argument (packages/ui-schema/src/getFields/getFields.test.ts:403)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))])), ("prefixItems", arr(vec![obj(vec![("type", s("number"))])]))])])?;
        let l_fields: V = call("getFields_getFields", &[l_schema.clone()])?;
        let l_propsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("properties")], false)?;
        let l_itemsChildren: V = method_of(&l_fields.clone(), "getStaticChildren", &[s("items")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_itemsChildren.clone(), &s("children"), true)?, "getIn", &[arr(vec![n(0.0), s("type")])], true)?) })();
        expect("toBe", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties when schema supports both object and array but only has properties
/// (packages/ui-schema/src/getFields/getFields.test.ts:412)
#[test]
fn from_js_ordered__getfields_getfields_line_412() {
    let test = "getFields › getStaticChildren method › should return properties when schema supports both object and array but only has properties (packages/ui-schema/src/getFields/getFields.test.ts:412)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("properties")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties when schema supports both object and array but only has properties
/// (packages/ui-schema/src/getFields/getFields.test.ts:413)
#[test]
fn from_js_ordered__getfields_getfields_line_413() {
    let test = "getFields › getStaticChildren method › should return properties when schema supports both object and array but only has properties (packages/ui-schema/src/getFields/getFields.test.ts:413)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("children"), true)?, "has", &[s("name")], true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties when prefer="items" but no items are defined
/// (packages/ui-schema/src/getFields/getFields.test.ts:423)
#[test]
fn from_js_ordered__getfields_getfields_line_423() {
    let test = "getFields › getStaticChildren method › should return properties when prefer=\"items\" but no items are defined (packages/ui-schema/src/getFields/getFields.test.ts:423)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[s("items")], false)?;
        let got: R = (|| -> R { Ok(get_key(&l_childrenInfo.clone(), &s("kind"), true)?) })();
        expect("toBe", got, Some(s("properties")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return properties when prefer="items" but no items are defined
/// (packages/ui-schema/src/getFields/getFields.test.ts:424)
#[test]
fn from_js_ordered__getfields_getfields_line_424() {
    let test = "getFields › getStaticChildren method › should return properties when prefer=\"items\" but no items are defined (packages/ui-schema/src/getFields/getFields.test.ts:424)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("object"), s("array")])), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[s("items")], false)?;
        let got: R = (|| -> R { Ok(method_of(&get_key(&l_childrenInfo.clone(), &s("children"), true)?, "has", &[s("name")], true)?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should return null if no static children are defined
/// (packages/ui-schema/src/getFields/getFields.test.ts:430)
#[test]
fn from_js_ordered__getfields_getfields_line_430() {
    let test = "getFields › getStaticChildren method › should return null if no static children are defined (packages/ui-schema/src/getFields/getFields.test.ts:430)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone()])?, "getStaticChildren", &[], false)?;
        let got: R = (|| -> R { Ok(l_childrenInfo.clone()) })();
        expect("toBeNull", got, None, false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should resolve and combine schemas within getStaticChildren
/// (packages/ui-schema/src/getFields/getFields.test.ts:458)
#[test]
fn from_js_ordered__getfields_getfields_line_458() {
    let test = "getFields › getStaticChildren method › should resolve and combine schemas within getStaticChildren (packages/ui-schema/src/getFields/getFields.test.ts:458)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refSchema: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("minLength", n(2.0))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refSchema = l_refSchema.clone(); lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_refSchema = l_refSchema.clone(); let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(l_refSchema.clone()) }) })]) } else { V::Undef })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("allOf", arr(vec![obj(vec![("$ref", s("#/definitions/name"))]), obj(vec![("description", s("A name"))])]))]))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticChildren", &[], false)?;
        let l_nameSchema: V = method_of(&get_key(&l_childrenInfo.clone(), &s("children"), true)?, "get", &[s("name")], true)?;
        let got: R = (|| -> R { Ok(method_of(&l_nameSchema.clone(), "get", &[s("title")], true)?) })();
        expect("toBe", got, Some(s("From Ref")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should resolve and combine schemas within getStaticChildren
/// (packages/ui-schema/src/getFields/getFields.test.ts:459)
#[test]
fn from_js_ordered__getfields_getfields_line_459() {
    let test = "getFields › getStaticChildren method › should resolve and combine schemas within getStaticChildren (packages/ui-schema/src/getFields/getFields.test.ts:459)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refSchema: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("minLength", n(2.0))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refSchema = l_refSchema.clone(); lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_refSchema = l_refSchema.clone(); let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(l_refSchema.clone()) }) })]) } else { V::Undef })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("allOf", arr(vec![obj(vec![("$ref", s("#/definitions/name"))]), obj(vec![("description", s("A name"))])]))]))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticChildren", &[], false)?;
        let l_nameSchema: V = method_of(&get_key(&l_childrenInfo.clone(), &s("children"), true)?, "get", &[s("name")], true)?;
        let got: R = (|| -> R { Ok(method_of(&l_nameSchema.clone(), "get", &[s("description")], true)?) })();
        expect("toBe", got, Some(s("A name")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// getFields › getStaticChildren method › should resolve and combine schemas within getStaticChildren
/// (packages/ui-schema/src/getFields/getFields.test.ts:460)
#[test]
fn from_js_ordered__getfields_getfields_line_460() {
    let test = "getFields › getStaticChildren method › should resolve and combine schemas within getStaticChildren (packages/ui-schema/src/getFields/getFields.test.ts:460)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refSchema: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("From Ref")), ("minLength", n(2.0))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refSchema = l_refSchema.clone(); lambda(move |args: &[V]| -> R { let l_canonicalRef: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_canonicalRef.clone(), s("#/definitions/name")])?) { obj(vec![("value", { let l_refSchema = l_refSchema.clone(); let l_canonicalRef = l_canonicalRef.clone(); lambda(move |args: &[V]| -> R { Ok(l_refSchema.clone()) }) })]) } else { V::Undef })) }) })]);
        let l_schema: V = call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("allOf", arr(vec![obj(vec![("$ref", s("#/definitions/name"))]), obj(vec![("description", s("A name"))])]))]))]))])])?;
        let l_childrenInfo: V = method_of(&call("getFields_getFields", &[l_schema.clone(), obj(vec![("resource", l_resource.clone())])])?, "getStaticChildren", &[], false)?;
        let l_nameSchema: V = method_of(&get_key(&l_childrenInfo.clone(), &s("children"), true)?, "get", &[s("name")], true)?;
        let got: R = (|| -> R { Ok(method_of(&l_nameSchema.clone(), "get", &[s("minLength")], true)?) })();
        expect("toBe", got, Some(n(2.0)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// resolveSchema › resolveSchema - $description (row 0)
/// (packages/ui-schema/src/getFields/getFields.test.ts:577)
#[test]
fn from_js_ordered__getfields_getfields_line_577() {
    let test = "resolveSchema › resolveSchema - $description (row 0) (packages/ui-schema/src/getFields/getFields.test.ts:577)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refContent: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("My Ref")), ("type", s("string"))])])?;
        let l_refWithAllOf: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("Ref with allOf")), ("allOf", arr(vec![obj(vec![("minLength", n(10.0))])]))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); lambda(move |args: &[V]| -> R { let l_ref: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/my-ref")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refContent.clone()) }) })]) } else { (if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/ref-with-allof")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refWithAllOf.clone()) }) })]) } else { V::Undef }) })) }) })]);
        let l__36_row: V = obj(vec![("description", s("should return same schema if no $ref or allOf")), ("schema", obj(vec![("type", s("string")), ("minLength", n(1.0))])), ("expected", obj(vec![("type", s("string")), ("minLength", n(1.0))]))]);
        let l__36_p0: V = l__36_row.clone();
        let l_schema: V = get_key(&l__36_p0.clone(), &s("schema"), false)?;
        let l_expected: V = get_key(&l__36_p0.clone(), &s("expected"), false)?;
        let l_options: V = get_key(&l__36_p0.clone(), &s("options"), false)?;
        let l_resolved: V = call("getFields_resolveSchema", &[call("createMap_fromJSOrdered", &[l_schema.clone()])?, l_options.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&l_resolved.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// resolveSchema › resolveSchema - $description (row 1)
/// (packages/ui-schema/src/getFields/getFields.test.ts:577)
#[test]
fn from_js_ordered__getfields_getfields_line_1() {
    let test = "resolveSchema › resolveSchema - $description (row 1) (packages/ui-schema/src/getFields/getFields.test.ts:577)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refContent: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("My Ref")), ("type", s("string"))])])?;
        let l_refWithAllOf: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("Ref with allOf")), ("allOf", arr(vec![obj(vec![("minLength", n(10.0))])]))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); lambda(move |args: &[V]| -> R { let l_ref: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/my-ref")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refContent.clone()) }) })]) } else { (if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/ref-with-allof")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refWithAllOf.clone()) }) })]) } else { V::Undef }) })) }) })]);
        let l__36_row: V = obj(vec![("description", s("should resolve a simple $ref")), ("schema", obj(vec![("$ref", s("#/def/my-ref")), ("description", s("Test"))])), ("options", obj(vec![("resource", l_resource.clone())])), ("expected", obj(vec![("title", s("My Ref")), ("type", s("string")), ("description", s("Test"))]))]);
        let l__36_p0: V = l__36_row.clone();
        let l_schema: V = get_key(&l__36_p0.clone(), &s("schema"), false)?;
        let l_expected: V = get_key(&l__36_p0.clone(), &s("expected"), false)?;
        let l_options: V = get_key(&l__36_p0.clone(), &s("options"), false)?;
        let l_resolved: V = call("getFields_resolveSchema", &[call("createMap_fromJSOrdered", &[l_schema.clone()])?, l_options.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&l_resolved.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// resolveSchema › resolveSchema - $description (row 2)
/// (packages/ui-schema/src/getFields/getFields.test.ts:577)
#[test]
fn from_js_ordered__getfields_getfields_line_2() {
    let test = "resolveSchema › resolveSchema - $description (row 2) (packages/ui-schema/src/getFields/getFields.test.ts:577)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refContent: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("My Ref")), ("type", s("string"))])])?;
        let l_refWithAllOf: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("Ref with allOf")), ("allOf", arr(vec![obj(vec![("minLength", n(10.0))])]))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); lambda(move |args: &[V]| -> R { let l_ref: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/my-ref")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refContent.clone()) }) })]) } else { (if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/ref-with-allof")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refWithAllOf.clone()) }) })]) } else { V::Undef }) })) }) })]);
        let l__36_row: V = obj(vec![("description", s("should handle a non-existent $ref gracefully")), ("schema", obj(vec![("$ref", s("#/def/non-existent")), ("description", s("Test"))])), ("options", obj(vec![("resource", l_resource.clone())])), ("expected", obj(vec![("description", s("Test"))]))]);
        let l__36_p0: V = l__36_row.clone();
        let l_schema: V = get_key(&l__36_p0.clone(), &s("schema"), false)?;
        let l_expected: V = get_key(&l__36_p0.clone(), &s("expected"), false)?;
        let l_options: V = get_key(&l__36_p0.clone(), &s("options"), false)?;
        let l_resolved: V = call("getFields_resolveSchema", &[call("createMap_fromJSOrdered", &[l_schema.clone()])?, l_options.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&l_resolved.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// resolveSchema › resolveSchema - $description (row 3)
/// (packages/ui-schema/src/getFields/getFields.test.ts:577)
#[test]
fn from_js_ordered__getfields_getfields_line_3() {
    let test = "resolveSchema › resolveSchema - $description (row 3) (packages/ui-schema/src/getFields/getFields.test.ts:577)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refContent: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("My Ref")), ("type", s("string"))])])?;
        let l_refWithAllOf: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("Ref with allOf")), ("allOf", arr(vec![obj(vec![("minLength", n(10.0))])]))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); lambda(move |args: &[V]| -> R { let l_ref: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/my-ref")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refContent.clone()) }) })]) } else { (if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/ref-with-allof")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refWithAllOf.clone()) }) })]) } else { V::Undef }) })) }) })]);
        let l__36_row: V = obj(vec![("description", s("should resolve a simple allOf")), ("schema", obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))]), obj(vec![("maxLength", n(10.0))])]))])), ("expected", obj(vec![("type", s("string")), ("minLength", n(5.0)), ("maxLength", n(10.0))]))]);
        let l__36_p0: V = l__36_row.clone();
        let l_schema: V = get_key(&l__36_p0.clone(), &s("schema"), false)?;
        let l_expected: V = get_key(&l__36_p0.clone(), &s("expected"), false)?;
        let l_options: V = get_key(&l__36_p0.clone(), &s("options"), false)?;
        let l_resolved: V = call("getFields_resolveSchema", &[call("createMap_fromJSOrdered", &[l_schema.clone()])?, l_options.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&l_resolved.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// resolveSchema › resolveSchema - $description (row 4)
/// (packages/ui-schema/src/getFields/getFields.test.ts:577)
#[test]
fn from_js_ordered__getfields_getfields_line_4() {
    let test = "resolveSchema › resolveSchema - $description (row 4) (packages/ui-schema/src/getFields/getFields.test.ts:577)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refContent: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("My Ref")), ("type", s("string"))])])?;
        let l_refWithAllOf: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("Ref with allOf")), ("allOf", arr(vec![obj(vec![("minLength", n(10.0))])]))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); lambda(move |args: &[V]| -> R { let l_ref: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/my-ref")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refContent.clone()) }) })]) } else { (if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/ref-with-allof")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refWithAllOf.clone()) }) })]) } else { V::Undef }) })) }) })]);
        let l__36_row: V = obj(vec![("description", s("should flatten nested allOf schemas")), ("schema", obj(vec![("type", s("object")), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))]), obj(vec![("allOf", arr(vec![obj(vec![("properties", obj(vec![("age", obj(vec![("type", s("number"))]))]))]), obj(vec![("properties", obj(vec![("city", obj(vec![("type", s("string"))]))]))])]))])]))])), ("expected", obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))])), ("age", obj(vec![("type", s("number"))])), ("city", obj(vec![("type", s("string"))]))]))]))]);
        let l__36_p0: V = l__36_row.clone();
        let l_schema: V = get_key(&l__36_p0.clone(), &s("schema"), false)?;
        let l_expected: V = get_key(&l__36_p0.clone(), &s("expected"), false)?;
        let l_options: V = get_key(&l__36_p0.clone(), &s("options"), false)?;
        let l_resolved: V = call("getFields_resolveSchema", &[call("createMap_fromJSOrdered", &[l_schema.clone()])?, l_options.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&l_resolved.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// resolveSchema › resolveSchema - $description (row 5)
/// (packages/ui-schema/src/getFields/getFields.test.ts:577)
#[test]
fn from_js_ordered__getfields_getfields_line_5() {
    let test = "resolveSchema › resolveSchema - $description (row 5) (packages/ui-schema/src/getFields/getFields.test.ts:577)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refContent: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("My Ref")), ("type", s("string"))])])?;
        let l_refWithAllOf: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("Ref with allOf")), ("allOf", arr(vec![obj(vec![("minLength", n(10.0))])]))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); lambda(move |args: &[V]| -> R { let l_ref: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/my-ref")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refContent.clone()) }) })]) } else { (if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/ref-with-allof")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refWithAllOf.clone()) }) })]) } else { V::Undef }) })) }) })]);
        let l__36_row: V = obj(vec![("description", s("should resolve a $ref within an allOf")), ("schema", obj(vec![("allOf", arr(vec![obj(vec![("$ref", s("#/def/my-ref"))]), obj(vec![("description", s("Combined"))])]))])), ("options", obj(vec![("resource", l_resource.clone())])), ("expected", obj(vec![("title", s("My Ref")), ("type", s("string")), ("description", s("Combined"))]))]);
        let l__36_p0: V = l__36_row.clone();
        let l_schema: V = get_key(&l__36_p0.clone(), &s("schema"), false)?;
        let l_expected: V = get_key(&l__36_p0.clone(), &s("expected"), false)?;
        let l_options: V = get_key(&l__36_p0.clone(), &s("options"), false)?;
        let l_resolved: V = call("getFields_resolveSchema", &[call("createMap_fromJSOrdered", &[l_schema.clone()])?, l_options.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&l_resolved.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// resolveSchema › resolveSchema - $description (row 6)
/// (packages/ui-schema/src/getFields/getFields.test.ts:577)
#[test]
fn from_js_ordered__getfields_getfields_line_6() {
    let test = "resolveSchema › resolveSchema - $description (row 6) (packages/ui-schema/src/getFields/getFields.test.ts:577)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_refContent: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("My Ref")), ("type", s("string"))])])?;
        let l_refWithAllOf: V = call("createMap_fromJSOrdered", &[obj(vec![("title", s("Ref with allOf")), ("allOf", arr(vec![obj(vec![("minLength", n(10.0))])]))])])?;
        let l_resource: V = obj(vec![("findRef", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); lambda(move |args: &[V]| -> R { let l_ref: V = arg(args, 0); Ok((if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/my-ref")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refContent.clone()) }) })]) } else { (if rt::truthy(&op("===", &[l_ref.clone(), s("#/def/ref-with-allof")])?) { obj(vec![("value", { let l_refContent = l_refContent.clone(); let l_refWithAllOf = l_refWithAllOf.clone(); let l_ref = l_ref.clone(); lambda(move |args: &[V]| -> R { Ok(l_refWithAllOf.clone()) }) })]) } else { V::Undef }) })) }) })]);
        let l__36_row: V = obj(vec![("description", s("should resolve an allOf within a $ref target")), ("schema", obj(vec![("$ref", s("#/def/ref-with-allof")), ("maxLength", n(20.0))])), ("options", obj(vec![("resource", l_resource.clone())])), ("expected", obj(vec![("title", s("Ref with allOf")), ("minLength", n(10.0)), ("maxLength", n(20.0))]))]);
        let l__36_p0: V = l__36_row.clone();
        let l_schema: V = get_key(&l__36_p0.clone(), &s("schema"), false)?;
        let l_expected: V = get_key(&l__36_p0.clone(), &s("expected"), false)?;
        let l_options: V = get_key(&l__36_p0.clone(), &s("options"), false)?;
        let l_resolved: V = call("getFields_resolveSchema", &[call("createMap_fromJSOrdered", &[l_schema.clone()])?, l_options.clone()])?;
        let got: R = (|| -> R { Ok(method_of(&l_resolved.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_909() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("title", s("Base"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("title", s("Sub")), ("description", s("Sub Desc"))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("title", s("Sub")), ("description", s("Sub Desc"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_7() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("title", s("Base")), ("description", s("Base Desc"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("title", s("Sub")), ("description", s("Sub Desc"))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("title", s("Base")), ("description", s("Base Desc")), ("allOf", arr(vec![obj(vec![("title", s("Sub")), ("description", s("Sub Desc"))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_8() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("t", obj(vec![("title", s("base-title"))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("t", obj(vec![("title", s("sub-title"))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("t", obj(vec![("title", s("sub-title"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_9() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("icon", s("base-icon")), ("size", s("m"))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", obj(vec![("icon", s("base-icon")), ("label", s("sub-label")), ("size", s("l"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_10() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("icon", s("base-icon")), ("size", s("m")), ("label", s("base-label"))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", obj(vec![("icon", s("base-icon")), ("label", s("base-label")), ("size", s("m"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_11() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("view", V::Null)])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])])?, V::Undef, V::Bool(false)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_12() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("view", V::Null)])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", V::Null)])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_13() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("icon", s("base-icon")), ("size", s("m")), ("label", s("base-label"))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", V::Null)])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", obj(vec![("icon", s("base-icon")), ("size", s("m")), ("label", s("base-label"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_14() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("icon", s("base-icon")), ("size", s("m")), ("label", s("base-label"))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", V::Null)])])?, V::Undef, V::Bool(false)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", V::Null)])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_15() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])])?, V::Undef, V::Bool(false)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_16() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("view", obj(vec![("label", s("sub-label")), ("size", s("l"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_17() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("number"), s("null")]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_18() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number"), s("boolean")]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("number"), s("null"), s("boolean")]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("boolean"), s("number")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_19() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("number")]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("number")]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("number"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_20() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("number")]))])])?, call("createMap_fromJSOrdered", &[obj(vec![])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("number")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_21() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("number")]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("number")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_22() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")]))])])?, call("createMap_fromJSOrdered", &[obj(vec![])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("string"), s("number")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_23() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", arr(vec![s("string"), s("number")]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", arr(vec![s("string"), s("number")]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_28() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, call("createMap_fromJSOrdered", &[obj(vec![])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_29() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_30() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", V::Null)])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_31() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", V::Null)])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_32() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", s("number"))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("allOf", arr(vec![obj(vec![("type", s("number"))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_33() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(1.0))])])?, call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("minLength", n(1.0)), ("type", s("string"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_34() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(1.0))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("minLength", n(1.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_35() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("properties", obj(vec![("age", obj(vec![("type", s("number"))]))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string"))])), ("age", obj(vec![("type", s("number"))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_36() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(2.0))]))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string")), ("minLength", n(2.0))]))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_38() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string")), ("minLength", n(10.0))]))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string")), ("minLength", n(5.0))]))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string")), ("minLength", n(10.0))]))])), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string")), ("minLength", n(5.0))]))]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_39() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("items", obj(vec![("minLength", n(2.0))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("items", obj(vec![("type", s("string")), ("minLength", n(2.0))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_40() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("items", obj(vec![("type", s("string")), ("minLength", n(10.0))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("items", obj(vec![("minLength", n(5.0))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("items", obj(vec![("type", s("string")), ("minLength", n(10.0))])), ("allOf", arr(vec![obj(vec![("items", obj(vec![("minLength", n(5.0))]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_41() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(10.0))])])?, call("createMap_fromJSOrdered", &[obj(vec![("maxLength", n(20.0))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("minLength", n(10.0)), ("maxLength", n(20.0))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_42() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(10.0))])])?, call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(5.0))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("minLength", n(10.0)), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_43() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(10.0)), ("allOf", arr(vec![obj(vec![("default", s("a"))])]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(5.0))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("minLength", n(10.0)), ("allOf", arr(vec![obj(vec![("default", s("a"))]), obj(vec![("minLength", n(5.0))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_44() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("size", s("m"))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("view", obj(vec![("size", s("m"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_45() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("string"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("view", obj(vec![("size", s("m"))]))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("string")), ("view", obj(vec![("size", s("m"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_46() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("minLength", n(10.0))]))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0)), ("maxLength", n(20.0))]))]))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", obj(vec![("name", obj(vec![("type", s("string")), ("minLength", n(10.0))]))])), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("minLength", n(5.0)), ("maxLength", n(20.0))]))]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_50() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", obj(vec![("type", s("string")), ("minLength", n(10.0))]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("items", obj(vec![("minLength", n(5.0))]))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", obj(vec![("type", s("string")), ("minLength", n(10.0))])), ("allOf", arr(vec![obj(vec![("items", obj(vec![("minLength", n(5.0))]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_51() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(10.0))])])?, call("createMap_fromJSOrdered", &[obj(vec![("minLength", n(5.0))])])?, V::Undef, V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("minLength", n(10.0)), ("allOf", arr(vec![obj(vec![("minLength", n(5.0))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_52() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("object")), ("properties", V::Bool(true))])])?, call("createMap_fromJSOrdered", &[obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("object")), ("properties", V::Bool(true)), ("allOf", arr(vec![obj(vec![("properties", obj(vec![("name", obj(vec![("type", s("string"))]))]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_53() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("array"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("items", obj(vec![("type", s("string"))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", obj(vec![("type", s("string"))]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_54() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))])]))])])?, call("createMap_fromJSOrdered", &[obj(vec![("items", obj(vec![("type", s("number"))]))])])?, V::Undef, V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("type", s("array")), ("items", arr(vec![obj(vec![("type", s("string"))])])), ("allOf", arr(vec![obj(vec![("items", obj(vec![("type", s("number"))]))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_55() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("default", s("base"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("default", s("sub"))])])?, arr(vec![s("default")]), V::Undef])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("default", s("sub"))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// combineSchema › combineSchema - $description
/// (packages/ui-schema/src/getFields/getFields.test.ts:909)
#[test]
fn from_js_ordered__getfields_getfields_line_56() {
    let test = "combineSchema › combineSchema - $description (packages/ui-schema/src/getFields/getFields.test.ts:909)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l_merged: V = call("getFields_combineSchema", &[call("createMap_fromJSOrdered", &[obj(vec![("default", s("base"))])])?, call("createMap_fromJSOrdered", &[obj(vec![("default", s("sub"))])])?, arr(vec![s("default")]), V::Bool(true)])?;
        let got: R = (|| -> R { Ok(method_of(&l_merged.clone(), "toJS", &[], false)?) })();
        expect("toStrictEqual", got, Some(obj(vec![("default", s("base")), ("allOf", arr(vec![obj(vec![("default", s("sub"))])]))])), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 0)
/// (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)
#[test]
fn create_map__schemarulestonative_schemarulestonative_line_18() {
    let test = "schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 0) (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![call("createMap_createMap", &[obj(vec![("minLength", n(10.0))])])?, { lambda(move |args: &[V]| -> R { let l_res: V = arg(args, 0); Ok(op("===", &[get_key(&l_res.clone(), &s("minLength"), false)?, n(10.0)])?) }) }, V::Bool(true)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_compare: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(invoke(&l_compare.clone(), &[call("schemaRulesToNative_schemaRulesToNative", &[l_schema.clone()])?])?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 1)
/// (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)
#[test]
fn create_map__schemarulestonative_schemarulestonative_line_1() {
    let test = "schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 1) (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![call("createMap_createMap", &[obj(vec![("maxLength", n(5.0))])])?, { lambda(move |args: &[V]| -> R { let l_res: V = arg(args, 0); Ok(op("===", &[get_key(&l_res.clone(), &s("maxLength"), false)?, n(5.0)])?) }) }, V::Bool(true)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_compare: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(invoke(&l_compare.clone(), &[call("schemaRulesToNative_schemaRulesToNative", &[l_schema.clone()])?])?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 2)
/// (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)
#[test]
fn create_map__schemarulestonative_schemarulestonative_line_2() {
    let test = "schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 2) (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![call("createMap_createMap", &[obj(vec![("minimum", n(1.0))])])?, { lambda(move |args: &[V]| -> R { let l_res: V = arg(args, 0); Ok(op("===", &[get_key(&l_res.clone(), &s("min"), false)?, n(1.0)])?) }) }, V::Bool(true)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_compare: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(invoke(&l_compare.clone(), &[call("schemaRulesToNative_schemaRulesToNative", &[l_schema.clone()])?])?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 3)
/// (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)
#[test]
fn create_map__schemarulestonative_schemarulestonative_line_3() {
    let test = "schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 3) (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![call("createMap_createMap", &[obj(vec![("maximum", n(2.0))])])?, { lambda(move |args: &[V]| -> R { let l_res: V = arg(args, 0); Ok(op("===", &[get_key(&l_res.clone(), &s("max"), false)?, n(2.0)])?) }) }, V::Bool(true)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_compare: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(invoke(&l_compare.clone(), &[call("schemaRulesToNative_schemaRulesToNative", &[l_schema.clone()])?])?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 4)
/// (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)
#[test]
fn create_map__schemarulestonative_schemarulestonative_line_4() {
    let test = "schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 4) (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![call("createMap_createMap", &[obj(vec![("multipleOf", n(4.0))])])?, { lambda(move |args: &[V]| -> R { let l_res: V = arg(args, 0); Ok(op("===", &[get_key(&l_res.clone(), &s("step"), false)?, n(4.0)])?) }) }, V::Bool(true)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_compare: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(invoke(&l_compare.clone(), &[call("schemaRulesToNative_schemaRulesToNative", &[l_schema.clone()])?])?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 5)
/// (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)
#[test]
fn create_map__schemarulestonative_schemarulestonative_line_5() {
    let test = "schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 5) (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![call("createMap_createMap", &[obj(vec![("pattern", s("*"))])])?, { lambda(move |args: &[V]| -> R { let l_res: V = arg(args, 0); Ok(op("===", &[get_key(&l_res.clone(), &s("pattern"), false)?, s("*")])?) }) }, V::Bool(true)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_compare: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(invoke(&l_compare.clone(), &[call("schemaRulesToNative_schemaRulesToNative", &[l_schema.clone()])?])?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 6)
/// (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)
#[test]
fn create_map__schemarulestonative_schemarulestonative_line_6() {
    let test = "schemaRulesToNative › schemaRulesToNative(undefined, undefined) (row 6) (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.test.ts:18)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let l__36_row: V = arr(vec![call("createMap_createMap", &[obj(vec![])])?, { lambda(move |args: &[V]| -> R { let l_res: V = arg(args, 0); Ok(op("===", &[get_key(&port_call("js.Object.keys", &[l_res.clone()])?, &s("length"), false)?, n(0.0)])?) }) }, V::Bool(true)]);
        let l_schema: V = get_key(&l__36_row.clone(), &n(0.0), false)?;
        let l_compare: V = get_key(&l__36_row.clone(), &n(1.0), false)?;
        let l_expected: V = get_key(&l__36_row.clone(), &n(2.0), false)?;
        let got: R = (|| -> R { Ok(invoke(&l_compare.clone(), &[call("schemaRulesToNative_schemaRulesToNative", &[l_schema.clone()])?])?) })();
        expect("toBe", got, Some(l_expected.clone()), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_62() {
    let test = "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIs", &[s("null"), s("null")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_1() {
    let test = "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("null"), s("string")]), s("null")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_2() {
    let test = "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("null"), s("string")]), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_3() {
    let test = "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("string")]), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_4() {
    let test = "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIs", &[s("string"), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_5() {
    let test = "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("string"), s("number")]), s("string")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIs - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)
#[test]
fn schema_type_is__schematypeis_schematypeis_line_6() {
    let test = "schemaTypeIs › schemaTypeIs - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:62)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIs", &[arr(vec![s("number")]), s("number")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_99() {
    let test = "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsNumeric", &[arr(vec![s("string")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_1() {
    let test = "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsNumeric", &[s("string")])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_2() {
    let test = "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsNumeric", &[arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_3() {
    let test = "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsNumeric", &[arr(vec![s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_4() {
    let test = "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsNumeric", &[s("number")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsNumeric - $type => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)
#[test]
fn schema_type_is_numeric__schematypeis_schematypeis_line_5() {
    let test = "schemaTypeIs › schemaTypeIsNumeric - $type => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:99)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsNumeric", &[s("integer")])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_173() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[s("string"), arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_1() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[s("number"), arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_2() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[s("integer"), arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_3() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("number")]), arr(vec![s("string")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_4() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("number")]), arr(vec![s("integer")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_5() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("number")]), arr(vec![s("string"), s("integer")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_6() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[arr(vec![s("string"), s("array")]), arr(vec![s("string"), s("integer")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_7() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[s("boolean"), arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_8() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[port_call("immutable.List", &[arr(vec![s("string"), s("array")])])?, arr(vec![s("string"), s("integer")])])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_9() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[port_call("immutable.List", &[arr(vec![s("string"), s("array")])])?, arr(vec![s("integer")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_10() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[V::Undef, arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected
/// (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)
#[test]
fn schema_type_is_any__schematypeis_schematypeis_line_11() {
    let test = "schemaTypeIs › schemaTypeIsAny - type: $type, expectedTypes: $expectedTypes => $expected (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.test.ts:173)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIs_schemaTypeIsAny", &[V::Null, arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_85() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[s("null"), s("null"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_1() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("null"), s("string")]), s("null"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_2() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("null"), s("string")]), s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_3() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("null"), s("string")]), s("string"), V::Null])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_4() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("string")]), s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_5() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[port_call("immutable.List", &[arr(vec![s("string")])])?, s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_6() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[s("string"), s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(true)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_7() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![s("string"), s("number")]), s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_8() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[port_call("immutable.List", &[arr(vec![s("string"), s("number")])])?, s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_9() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[arr(vec![]), s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)
#[test]
fn schema_type_is_distinct__schematypeisdistinct_schematypeisdistinct_line_10() {
    let test = "schemaTypeIsDistinct › schemaTypeIsDistinct - $type => $expected (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.test.ts:85)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeIsDistinct_schemaTypeIsDistinct", &[V::Null, s("string"), V::Undef])?) })();
        expect("toBe", got, Some(V::Bool(false)), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_83() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[V::Null])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_1() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[V::Undef])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_2() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[n(123.0)])?) })();
        expect("toBe", got, Some(V::Undef), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_3() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[s("abc")])?) })();
        expect("toBe", got, Some(s("abc")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_4() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[s("string")])?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_5() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("null")])])?) })();
        expect("toBe", got, Some(s("null")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_6() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("string")])])?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_7() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("null"), s("string")])])?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_8() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("string"), s("number")])])?) })();
        expect("toBe", got, Some(s("number+string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_9() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("number"), s("string")])])?) })();
        expect("toBe", got, Some(s("number+string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_10() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[arr(vec![s("null"), s("string"), s("number"), s("boolean")])])?) })();
        expect("toBe", got, Some(s("boolean+number+string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_11() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[port_call("immutable.List", &[arr(vec![s("number")])])?])?) })();
        expect("toBe", got, Some(s("number")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_12() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[port_call("immutable.List", &[arr(vec![s("number"), s("string")])])?])?) })();
        expect("toBe", got, Some(s("number+string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}

/// schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected
/// (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)
#[test]
fn schema_type_to_distinct__schematypetodistinct_schematypetodistinct_line_13() {
    let test = "schemaTypeToDistinct › schemaTypeToDistinct - $type => $expected (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.test.ts:83)";
    let r: Result<(), V> = (|| -> Result<(), V> {
        let got: R = (|| -> R { Ok(call("schemaTypeToDistinct_schemaTypeToDistinct", &[port_call("immutable.List", &[arr(vec![s("null"), s("string")])])?])?) })();
        expect("toBe", got, Some(s("string")), false, test);
        Ok(())
    })();
    steps_ran(r, test);
}
