// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;


/// typed entry of typeToString_typeToString (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_typeToString_typeToString(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_typeToString_typeToString(bound, a_0)); }
    let v_type: &V = a_0;
    return Ok((if (type_is(v_type, "string")) { (*v_type).clone() } else { (if (truthy(&not(&is_undefined(v_type))) && truthy(&has_property(v_type, &crate::lit!("join"))?)) { string_join(v_type, &crate::lit!(", "))? } else { crate::lit!("") }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// typeToString (packages/dictionary/src/typeToString/typeToString.ts)
/// @origin @ui-schema/dictionary@0.0.0/typeToString/typeToString.ts:1#typeToString
pub fn p_typeToString_typeToString(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_typeToString_typeToString(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_type = args.get(0).unwrap_or(&V::Undef);
    return Ok((if (type_is(v_type, "string")) { (*v_type).clone() } else { (if (truthy(&not(&is_undefined(v_type))) && truthy(&has_property(v_type, &crate::lit!("join"))?)) { string_join(v_type, &crate::lit!(", "))? } else { crate::lit!("") }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dnd (made once)
/// @origin @ui-schema/dictionary@0.0.0/de/dnd.ts:1#dnd (made once)
pub fn p_de_dnd_dnd_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_de_dnd_dnd_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_de_dnd_dnd_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("de_dnd_dnd_value"))?) {
        return Ok(property(&v_app, &crate::lit!("de_dnd_dnd_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("de_dnd_dnd_value"), obj_lit(vec![("dnd-close-selection", crate::lit!("Schließe Auswahl")), ("dnd-add-new", crate::rt::with_typed(proc_value(p_de_dnd_dnd_value_lambda_8, vec![], "dnd-add-new"), 2209869151, t_de_dnd_dnd_value_lambda_8 as usize)), ("dnd-add-a-block", crate::rt::with_typed(proc_value(p_de_dnd_dnd_value_lambda_9, vec![], "dnd-add-a-block"), 2209869151, t_de_dnd_dnd_value_lambda_9 as usize)), ("dnd-selection-title", crate::lit!("Wähle Block")), ("dnd-show-block-info", crate::lit!("Zeige Info")), ("dnd-close-all", crate::lit!("Schließe Alle")), ("dnd-open-all", crate::lit!("Öffne alle")), ("dnd-move-up-down", crate::lit!("Verschiebe hoch oder runter"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("de_dnd_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// errors (made once)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:20#errors (made once)
pub fn p_de_errors_errors_value(bound: &[V], args: &[V]) -> R {
    let mut v_field_1 = crate::rt::Lv::undef();
    let mut v_map_2 = crate::rt::Lv::undef();
    let mut v_field_3 = crate::rt::Lv::undef();
    let mut v_map_4 = crate::rt::Lv::undef();
    let mut v_field_5 = crate::rt::Lv::undef();
    let mut v_map_6 = crate::rt::Lv::undef();
    let mut v_field_7 = crate::rt::Lv::undef();
    let mut v_map_8 = crate::rt::Lv::undef();
    let mut v_field_9 = crate::rt::Lv::undef();
    let mut v_map_10 = crate::rt::Lv::undef();
    let mut v_field_11 = crate::rt::Lv::undef();
    let mut v_map_12 = crate::rt::Lv::undef();
    let mut v_field_13 = crate::rt::Lv::undef();
    let mut v_map_14 = crate::rt::Lv::undef();
    let mut v_field_15 = crate::rt::Lv::undef();
    let mut v_map_16 = crate::rt::Lv::undef();
    let mut v_field_17 = crate::rt::Lv::undef();
    let mut v_map_18 = crate::rt::Lv::undef();
    let mut v_field_19 = crate::rt::Lv::undef();
    let mut v_map_20 = crate::rt::Lv::undef();
    let mut v_field_21 = crate::rt::Lv::undef();
    let mut v_map_22 = crate::rt::Lv::undef();
    let mut v_field_23 = crate::rt::Lv::undef();
    let mut v_map_24 = crate::rt::Lv::undef();
    let mut v_field_25 = crate::rt::Lv::undef();
    let mut v_map_26 = crate::rt::Lv::undef();
    let mut v_field_27 = crate::rt::Lv::undef();
    let mut v_map_28 = crate::rt::Lv::undef();
    let mut v_field_29 = crate::rt::Lv::undef();
    let mut v_map_30 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("de_errors_errors_value"))?) {
        return Ok(property(&v_app, &crate::lit!("de_errors_errors_value"))?);
    } else {
        crate::rt::put_v(&mut *v_field_1, crate::lit!("Bitte fülle das Feld aus."));
        crate::rt::put_v(&mut *v_map_2, obj(vec![]));
        let _ = put(&*v_map_2, &crate::lit!("required-not-set"), v_field_1.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_3, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_10, vec![], "const-mismatch"), 2209869151, t_de_errors_errors_value_lambda_10 as usize));
        crate::rt::put_v(&mut *v_map_4, obj(vec![]));
        let _ = put(&*v_map_4, &crate::lit!("const-mismatch"), v_field_3.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_5, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_11, vec![], "enum-mismatch"), 2209869151, t_de_errors_errors_value_lambda_11 as usize));
        crate::rt::put_v(&mut *v_map_6, obj(vec![]));
        let _ = put(&*v_map_6, &crate::lit!("enum-mismatch"), v_field_5.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_7, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_12, vec![], "one-of-is-invalid"), 2876370679, t_de_errors_errors_value_lambda_12 as usize));
        crate::rt::put_v(&mut *v_map_8, obj(vec![]));
        let _ = put(&*v_map_8, &crate::lit!("one-of-is-invalid"), v_field_7.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_9, crate::lit!("Entferne Duplikate aus der Liste."));
        crate::rt::put_v(&mut *v_map_10, obj(vec![]));
        let _ = put(&*v_map_10, &crate::lit!("duplicate-items"), v_field_9.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_11, crate::lit!("Minimum ein Eintrag muss wie spezifiziert existieren."));
        crate::rt::put_v(&mut *v_map_12, obj(vec![]));
        let _ = put(&*v_map_12, &crate::lit!("not-found-contains"), v_field_11.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_13, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_13, vec![], "min-length"), 2209869151, t_de_errors_errors_value_lambda_13 as usize));
        crate::rt::put_v(&mut *v_map_14, obj(vec![]));
        let _ = put(&*v_map_14, &crate::lit!("min-length"), v_field_13.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_15, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_14, vec![], "max-length"), 2209869151, t_de_errors_errors_value_lambda_14 as usize));
        crate::rt::put_v(&mut *v_map_16, obj(vec![]));
        let _ = put(&*v_map_16, &crate::lit!("max-length"), v_field_15.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_17, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_15, vec![], "multiple-of"), 2209869151, t_de_errors_errors_value_lambda_15 as usize));
        crate::rt::put_v(&mut *v_map_18, obj(vec![]));
        let _ = put(&*v_map_18, &crate::lit!("multiple-of"), v_field_17.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_19, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_16, vec![], "pattern-not-matching"), 2209869151, t_de_errors_errors_value_lambda_16 as usize));
        crate::rt::put_v(&mut *v_map_20, obj(vec![]));
        let _ = put(&*v_map_20, &crate::lit!("pattern-not-matching"), v_field_19.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_21, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_17, vec![], "wrong-type"), 2209869151, t_de_errors_errors_value_lambda_17 as usize));
        crate::rt::put_v(&mut *v_map_22, obj(vec![]));
        let _ = put(&*v_map_22, &crate::lit!("wrong-type"), v_field_21.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_23, crate::lit!("Darf nur spezifizierte Elemente enthalten, entferne die weiteren."));
        crate::rt::put_v(&mut *v_map_24, obj(vec![]));
        let _ = put(&*v_map_24, &crate::lit!("additional-items"), v_field_23.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_25, crate::lit!("Darf nur spezifizierte Eigenschaften enthalten, entferne die weiteren."));
        crate::rt::put_v(&mut *v_map_26, obj(vec![]));
        let _ = put(&*v_map_26, &crate::lit!("additional-properties"), v_field_25.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_27, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_18, vec![], "min-contains"), 2209869151, t_de_errors_errors_value_lambda_18 as usize));
        crate::rt::put_v(&mut *v_map_28, obj(vec![]));
        let _ = put(&*v_map_28, &crate::lit!("min-contains"), v_field_27.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_29, crate::rt::with_typed(proc_value(p_de_errors_errors_value_lambda_19, vec![], "max-contains"), 2209869151, t_de_errors_errors_value_lambda_19 as usize));
        crate::rt::put_v(&mut *v_map_30, obj(vec![]));
        let _ = put(&*v_map_30, &crate::lit!("max-contains"), v_field_29.clone()).map(|_| V::Null)?;
        let _ = put(&v_app, &crate::lit!("de_errors_errors_value"), merge_list(&[v_map_2.clone(), v_map_4.clone(), v_map_6.clone(), v_map_8.clone(), v_map_10.clone(), v_map_12.clone(), v_map_14.clone(), v_map_16.clone(), v_map_18.clone(), v_map_20.clone(), v_map_22.clone(), v_map_24.clone(), v_map_26.clone(), v_map_28.clone(), v_map_30.clone()])?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("de_errors_errors_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// formats (made once)
/// @origin @ui-schema/dictionary@0.0.0/de/formats.ts:1#formats (made once)
pub fn p_de_formats_formats_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_de_formats_formats_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_de_formats_formats_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("de_formats_formats_value"))?) {
        return Ok(property(&v_app, &crate::lit!("de_formats_formats_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("de_formats_formats_value"), obj_lit(vec![("css", crate::lit!("CSS")), ("mysql", crate::lit!("MySQL")), ("php", crate::lit!("PHP")), ("html", crate::lit!("HTML")), ("js", crate::lit!("JS")), ("json", crate::lit!("JSON")), ("jsx", crate::lit!("ReactJS")), ("tsx", crate::lit!("ReactTS")), ("ts", crate::lit!("Typescript")), ("nodejs", crate::lit!("NodeJS"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("de_formats_formats_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// labels (made once)
/// @origin @ui-schema/dictionary@0.0.0/de/labels.ts:1#labels (made once)
pub fn p_de_labels_labels_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_de_labels_labels_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_de_labels_labels_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("de_labels_labels_value"))?) {
        return Ok(property(&v_app, &crate::lit!("de_labels_labels_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("de_labels_labels_value"), obj_lit(vec![("loading", crate::lit!("Lade..")), ("ok", crate::lit!("Ok")), ("add", crate::lit!("Hinzufügen")), ("remove", crate::lit!("Entfernen")), ("delete", crate::lit!("Löschen")), ("delete-confirm", crate::lit!("Wirklich löschen?")), ("add-number", crate::lit!("Neue Nummer")), ("add-entry", crate::lit!("Neuer Eintrag")), ("entry", crate::lit!("Eintrag")), ("remove-entry", crate::lit!("Entferne Eintrag")), ("add-item", crate::rt::with_typed(proc_value(p_de_labels_labels_value_lambda_20, vec![], "add-item"), 591552515, t_de_labels_labels_value_lambda_20 as usize)), ("remove-item", crate::rt::with_typed(proc_value(p_de_labels_labels_value_lambda_21, vec![], "remove-item"), 591552515, t_de_labels_labels_value_lambda_21 as usize)), ("add-row", crate::lit!("Neue Zeile")), ("remove-row", crate::lit!("Lösche Zeile")), ("remove-rows", crate::lit!("Lösche Zeilen")), ("move-up", crate::lit!("Nach oben")), ("move-down", crate::lit!("Nach unten")), ("move-to-position", crate::rt::with_typed(proc_value(p_de_labels_labels_value_lambda_22, vec![], "move-to-position"), 2209869151, t_de_labels_labels_value_lambda_22 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("de_labels_labels_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// pagination (made once)
/// @origin @ui-schema/dictionary@0.0.0/de/pagination.ts:1#pagination (made once)
pub fn p_de_pagination_pagination_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_de_pagination_pagination_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_de_pagination_pagination_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("de_pagination_pagination_value"))?) {
        return Ok(property(&v_app, &crate::lit!("de_pagination_pagination_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("de_pagination_pagination_value"), obj_lit(vec![("first-page", crate::lit!("Erste Seite")), ("prev-page", crate::lit!("Vorherige Seite")), ("next-page", crate::lit!("Nächste Seite")), ("last-page", crate::lit!("Letzte Seite")), ("total", crate::lit!("Gesamt")), ("rows-per-page", crate::lit!("Zeilen pro Seite")), ("of", crate::lit!("von")), ("all", crate::lit!("alle"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("de_pagination_pagination_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// richText (made once)
/// @origin @ui-schema/dictionary@0.0.0/de/richText.ts:1#richText (made once)
pub fn p_de_richText_richText_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_de_richText_richText_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_de_richText_richText_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("de_richText_richText_value"))?) {
        return Ok(property(&v_app, &crate::lit!("de_richText_richText_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("de_richText_richText_value"), obj_lit(vec![("rich-text-h1", crate::lit!("Überschrift 1")), ("rich-text-h2", crate::lit!("Überschrift 2")), ("rich-text-h3", crate::lit!("Überschrift 3")), ("rich-text-h4", crate::lit!("Überschrift 4")), ("rich-text-h5", crate::lit!("Überschrift 5")), ("rich-text-h6", crate::lit!("Überschrift 6")), ("rich-text-quote", crate::lit!("Zitat")), ("rich-text-li", crate::lit!("Liste")), ("rich-text-ol", crate::lit!("Geordnete Liste")), ("rich-text-code", crate::lit!("Code Block")), ("rich-text-code-inline", crate::lit!("Code Part")), ("rich-text-bold", crate::lit!("Format Fett")), ("rich-text-italic", crate::lit!("Format Kursiv")), ("rich-text-underline", crate::lit!("Format Unterstrichen")), ("rich-text-enabled-markdown", crate::lit!("unterstützt MarkDown"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("de_richText_richText_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dnd (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:1#dnd (made once)
pub fn p_en_dnd_dnd_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_en_dnd_dnd_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_en_dnd_dnd_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_dnd_dnd_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_dnd_dnd_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_dnd_dnd_value"), obj_lit(vec![("dnd-close-selection", crate::lit!("Close Selection")), ("dnd-add-new", crate::rt::with_typed(proc_value(p_en_dnd_dnd_value_lambda_23, vec![], "dnd-add-new"), 2209869151, t_en_dnd_dnd_value_lambda_23 as usize)), ("dnd-add-a-block", crate::rt::with_typed(proc_value(p_en_dnd_dnd_value_lambda_24, vec![], "dnd-add-a-block"), 2209869151, t_en_dnd_dnd_value_lambda_24 as usize)), ("dnd-selection-title", crate::lit!("Select Block")), ("dnd-show-block-info", crate::lit!("Show Info")), ("dnd-close-all", crate::lit!("Close All")), ("dnd-open-all", crate::lit!("Open All")), ("dnd-move-up-down", crate::lit!("Move up or down"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_dnd_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// errors (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:20#errors (made once)
pub fn p_en_errors_errors_value(bound: &[V], args: &[V]) -> R {
    let mut v_field_1 = crate::rt::Lv::undef();
    let mut v_map_2 = crate::rt::Lv::undef();
    let mut v_field_3 = crate::rt::Lv::undef();
    let mut v_map_4 = crate::rt::Lv::undef();
    let mut v_field_5 = crate::rt::Lv::undef();
    let mut v_map_6 = crate::rt::Lv::undef();
    let mut v_field_7 = crate::rt::Lv::undef();
    let mut v_map_8 = crate::rt::Lv::undef();
    let mut v_field_9 = crate::rt::Lv::undef();
    let mut v_map_10 = crate::rt::Lv::undef();
    let mut v_field_11 = crate::rt::Lv::undef();
    let mut v_map_12 = crate::rt::Lv::undef();
    let mut v_field_13 = crate::rt::Lv::undef();
    let mut v_map_14 = crate::rt::Lv::undef();
    let mut v_field_15 = crate::rt::Lv::undef();
    let mut v_map_16 = crate::rt::Lv::undef();
    let mut v_field_17 = crate::rt::Lv::undef();
    let mut v_map_18 = crate::rt::Lv::undef();
    let mut v_field_19 = crate::rt::Lv::undef();
    let mut v_map_20 = crate::rt::Lv::undef();
    let mut v_field_21 = crate::rt::Lv::undef();
    let mut v_map_22 = crate::rt::Lv::undef();
    let mut v_field_23 = crate::rt::Lv::undef();
    let mut v_map_24 = crate::rt::Lv::undef();
    let mut v_field_25 = crate::rt::Lv::undef();
    let mut v_map_26 = crate::rt::Lv::undef();
    let mut v_field_27 = crate::rt::Lv::undef();
    let mut v_map_28 = crate::rt::Lv::undef();
    let mut v_field_29 = crate::rt::Lv::undef();
    let mut v_map_30 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_errors_errors_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_errors_errors_value"))?);
    } else {
        crate::rt::put_v(&mut *v_field_1, crate::lit!("Please fill out this field."));
        crate::rt::put_v(&mut *v_map_2, obj(vec![]));
        let _ = put(&*v_map_2, &crate::lit!("required-not-set"), v_field_1.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_3, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_25, vec![], "const-mismatch"), 2209869151, t_en_errors_errors_value_lambda_25 as usize));
        crate::rt::put_v(&mut *v_map_4, obj(vec![]));
        let _ = put(&*v_map_4, &crate::lit!("const-mismatch"), v_field_3.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_5, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_26, vec![], "enum-mismatch"), 2209869151, t_en_errors_errors_value_lambda_26 as usize));
        crate::rt::put_v(&mut *v_map_6, obj(vec![]));
        let _ = put(&*v_map_6, &crate::lit!("enum-mismatch"), v_field_5.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_7, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_27, vec![], "one-of-is-invalid"), 2876370679, t_en_errors_errors_value_lambda_27 as usize));
        crate::rt::put_v(&mut *v_map_8, obj(vec![]));
        let _ = put(&*v_map_8, &crate::lit!("one-of-is-invalid"), v_field_7.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_9, crate::lit!("Remove duplicate entries."));
        crate::rt::put_v(&mut *v_map_10, obj(vec![]));
        let _ = put(&*v_map_10, &crate::lit!("duplicate-items"), v_field_9.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_11, crate::lit!("Minimum one entry must exist like specified."));
        crate::rt::put_v(&mut *v_map_12, obj(vec![]));
        let _ = put(&*v_map_12, &crate::lit!("not-found-contains"), v_field_11.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_13, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_28, vec![], "min-length"), 2209869151, t_en_errors_errors_value_lambda_28 as usize));
        crate::rt::put_v(&mut *v_map_14, obj(vec![]));
        let _ = put(&*v_map_14, &crate::lit!("min-length"), v_field_13.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_15, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_29, vec![], "max-length"), 2209869151, t_en_errors_errors_value_lambda_29 as usize));
        crate::rt::put_v(&mut *v_map_16, obj(vec![]));
        let _ = put(&*v_map_16, &crate::lit!("max-length"), v_field_15.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_17, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_30, vec![], "multiple-of"), 2209869151, t_en_errors_errors_value_lambda_30 as usize));
        crate::rt::put_v(&mut *v_map_18, obj(vec![]));
        let _ = put(&*v_map_18, &crate::lit!("multiple-of"), v_field_17.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_19, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_31, vec![], "pattern-not-matching"), 2209869151, t_en_errors_errors_value_lambda_31 as usize));
        crate::rt::put_v(&mut *v_map_20, obj(vec![]));
        let _ = put(&*v_map_20, &crate::lit!("pattern-not-matching"), v_field_19.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_21, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_32, vec![], "wrong-type"), 2209869151, t_en_errors_errors_value_lambda_32 as usize));
        crate::rt::put_v(&mut *v_map_22, obj(vec![]));
        let _ = put(&*v_map_22, &crate::lit!("wrong-type"), v_field_21.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_23, crate::lit!("Must have only specified items, remove the additional."));
        crate::rt::put_v(&mut *v_map_24, obj(vec![]));
        let _ = put(&*v_map_24, &crate::lit!("additional-items"), v_field_23.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_25, crate::lit!("Must have only specified properties, remove the additional."));
        crate::rt::put_v(&mut *v_map_26, obj(vec![]));
        let _ = put(&*v_map_26, &crate::lit!("additional-properties"), v_field_25.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_27, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_33, vec![], "min-contains"), 2209869151, t_en_errors_errors_value_lambda_33 as usize));
        crate::rt::put_v(&mut *v_map_28, obj(vec![]));
        let _ = put(&*v_map_28, &crate::lit!("min-contains"), v_field_27.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_field_29, crate::rt::with_typed(proc_value(p_en_errors_errors_value_lambda_34, vec![], "max-contains"), 2209869151, t_en_errors_errors_value_lambda_34 as usize));
        crate::rt::put_v(&mut *v_map_30, obj(vec![]));
        let _ = put(&*v_map_30, &crate::lit!("max-contains"), v_field_29.clone()).map(|_| V::Null)?;
        let _ = put(&v_app, &crate::lit!("en_errors_errors_value"), merge_list(&[v_map_2.clone(), v_map_4.clone(), v_map_6.clone(), v_map_8.clone(), v_map_10.clone(), v_map_12.clone(), v_map_14.clone(), v_map_16.clone(), v_map_18.clone(), v_map_20.clone(), v_map_22.clone(), v_map_24.clone(), v_map_26.clone(), v_map_28.clone(), v_map_30.clone()])?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_errors_errors_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// formats (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/formats.ts:1#formats (made once)
pub fn p_en_formats_formats_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_en_formats_formats_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_en_formats_formats_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_formats_formats_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_formats_formats_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_formats_formats_value"), obj_lit(vec![("css", crate::lit!("CSS")), ("mysql", crate::lit!("MySQL")), ("php", crate::lit!("PHP")), ("html", crate::lit!("HTML")), ("js", crate::lit!("JS")), ("json", crate::lit!("JSON")), ("jsx", crate::lit!("ReactJS")), ("tsx", crate::lit!("ReactTS")), ("ts", crate::lit!("Typescript")), ("nodejs", crate::lit!("NodeJS"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_formats_formats_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// labels (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:1#labels (made once)
pub fn p_en_labels_labels_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_en_labels_labels_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_en_labels_labels_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_labels_labels_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_labels_labels_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_labels_labels_value"), obj_lit(vec![("loading", crate::lit!("Loading")), ("ok", crate::lit!("Ok")), ("add", crate::lit!("Add")), ("remove", crate::lit!("Remove")), ("delete", crate::lit!("Delete")), ("delete-confirm", crate::lit!("Confirm deletion")), ("add-number", crate::lit!("Add number")), ("add-entry", crate::lit!("Add entry")), ("entry", crate::lit!("Entry")), ("remove-entry", crate::lit!("Remove entry")), ("add-item", crate::rt::with_typed(proc_value(p_en_labels_labels_value_lambda_35, vec![], "add-item"), 591552515, t_en_labels_labels_value_lambda_35 as usize)), ("remove-item", crate::rt::with_typed(proc_value(p_en_labels_labels_value_lambda_36, vec![], "remove-item"), 591552515, t_en_labels_labels_value_lambda_36 as usize)), ("add-row", crate::lit!("Add row")), ("remove-row", crate::lit!("Remove row")), ("remove-rows", crate::lit!("Remove rows")), ("move-up", crate::lit!("Move up")), ("move-down", crate::lit!("Move down")), ("move-to-position", crate::rt::with_typed(proc_value(p_en_labels_labels_value_lambda_37, vec![], "move-to-position"), 2209869151, t_en_labels_labels_value_lambda_37 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_labels_labels_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// pagination (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/pagination.ts:1#pagination (made once)
pub fn p_en_pagination_pagination_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_en_pagination_pagination_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_en_pagination_pagination_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_pagination_pagination_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_pagination_pagination_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_pagination_pagination_value"), obj_lit(vec![("first-page", crate::lit!("First page")), ("prev-page", crate::lit!("Prev. page")), ("next-page", crate::lit!("Next page")), ("last-page", crate::lit!("Last page")), ("total", crate::lit!("Total")), ("rows-per-page", crate::lit!("Rows per page")), ("of", crate::lit!("of")), ("all", crate::lit!("all"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_pagination_pagination_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// richText (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/richText.ts:1#richText (made once)
pub fn p_en_richText_richText_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_en_richText_richText_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_en_richText_richText_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_richText_richText_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_richText_richText_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_richText_richText_value"), obj_lit(vec![("rich-text-h1", crate::lit!("Headline 1")), ("rich-text-h2", crate::lit!("Headline 2")), ("rich-text-h3", crate::lit!("Headline 3")), ("rich-text-h4", crate::lit!("Headline 4")), ("rich-text-h5", crate::lit!("Headline 5")), ("rich-text-h6", crate::lit!("Headline 6")), ("rich-text-quote", crate::lit!("Quote")), ("rich-text-li", crate::lit!("List")), ("rich-text-ol", crate::lit!("Ordered List")), ("rich-text-code", crate::lit!("Code Block")), ("rich-text-code-inline", crate::lit!("Code Part")), ("rich-text-bold", crate::lit!("Format Bold")), ("rich-text-italic", crate::lit!("Format Italic")), ("rich-text-underline", crate::lit!("Format Underline")), ("rich-text-enabled-markdown", crate::lit!("MarkDown enabled"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_richText_richText_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_dnd_dnd_value_lambda_8 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_dnd_dnd_value_lambda_8(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_dnd_dnd_value_lambda_8(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("de")])], false, false, "context.getIn")?);
    return Ok((if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("Block") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_dnd_dnd_value_lambda_8 (packages/dictionary/src/de/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/dnd.ts:5#de_dnd_dnd_value_lambda_8
pub fn p_de_dnd_dnd_value_lambda_8(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_dnd_dnd_value_lambda_8(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("de")])], false, false, "context.getIn")?);
    return Ok((if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("Block") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_dnd_dnd_value_lambda_9 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_dnd_dnd_value_lambda_9(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_dnd_dnd_value_lambda_9(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("de")])], false, false, "context.getIn")?);
    return Ok((if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("Block") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_dnd_dnd_value_lambda_9 (packages/dictionary/src/de/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/dnd.ts:6#de_dnd_dnd_value_lambda_9
pub fn p_de_dnd_dnd_value_lambda_9(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_dnd_dnd_value_lambda_9(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("de")])], false, false, "context.getIn")?);
    return Ok((if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("Block") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_10 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_10(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_10(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Erwartet wird der Wert: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("const")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_10 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:22#de_errors_errors_value_lambda_10
pub fn p_de_errors_errors_value_lambda_10(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_10(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Erwartet wird der Wert: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("const")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_11 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_11(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_11(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Bitte wähle einen validen Eintrag, z.B.: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("enum")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_11 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:23#de_errors_errors_value_lambda_11
pub fn p_de_errors_errors_value_lambda_11(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_11(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Bitte wähle einen validen Eintrag, z.B.: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("enum")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_12 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_12(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_12(bound)); }
    return Ok(crate::lit!("Bitte wähle einen validen Eintrag."));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_12 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:25#de_errors_errors_value_lambda_12
pub fn p_de_errors_errors_value_lambda_12(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_12(bound);
        }
    }
    return Ok(crate::lit!("Bitte wähle einen validen Eintrag."));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_13 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_13(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_13(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_6, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_t_5, add(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?), &n(1.0_f64))?);
        } else {
            crate::rt::put_v(&mut *v_t_5, crate::lit!("-"));
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    return Ok(add(&add(&crate::lit!("Min. Länge: "), &string_of(&*v_t_6)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_13 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:28#de_errors_errors_value_lambda_13
pub fn p_de_errors_errors_value_lambda_13(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_13(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_6, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_t_5, add(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?), &n(1.0_f64))?);
        } else {
            crate::rt::put_v(&mut *v_t_5, crate::lit!("-"));
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    return Ok(add(&add(&crate::lit!("Min. Länge: "), &string_of(&*v_t_6)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_14 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_14(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_14(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_9, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_called_4, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?);
            crate::rt::put_v(&mut *v_t_8, (match (&*v_called_4,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_4, &n(1.0_f64))? }));
        } else {
            if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?)))) {
                crate::rt::put_v(&mut *v_called_6, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?);
                crate::rt::put_v(&mut *v_t_7, (match (&*v_called_6,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_6, &n(1.0_f64))? }));
            } else {
                crate::rt::put_v(&mut *v_t_7, crate::lit!("-"));
            }
            crate::rt::put_v(&mut *v_t_8, v_t_7.clone());
        }
        crate::rt::put_v(&mut *v_t_9, v_t_8.clone());
    }
    return Ok(add(&add(&crate::lit!("Max. Länge: "), &string_of(&*v_t_9)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_14 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:29#de_errors_errors_value_lambda_14
pub fn p_de_errors_errors_value_lambda_14(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_14(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_9, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_called_4, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?);
            crate::rt::put_v(&mut *v_t_8, (match (&*v_called_4,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_4, &n(1.0_f64))? }));
        } else {
            if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?)))) {
                crate::rt::put_v(&mut *v_called_6, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?);
                crate::rt::put_v(&mut *v_t_7, (match (&*v_called_6,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_6, &n(1.0_f64))? }));
            } else {
                crate::rt::put_v(&mut *v_t_7, crate::lit!("-"));
            }
            crate::rt::put_v(&mut *v_t_8, v_t_7.clone());
        }
        crate::rt::put_v(&mut *v_t_9, v_t_8.clone());
    }
    return Ok(add(&add(&crate::lit!("Max. Länge: "), &string_of(&*v_t_9)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_15 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_15(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_15(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Erwartet ein mehrfaches von "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_15 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:34#de_errors_errors_value_lambda_15
pub fn p_de_errors_errors_value_lambda_15(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_15(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Erwartet ein mehrfaches von "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_16 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_16(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_16(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_t_3 = crate::rt::Lv::of((method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("patternError"), crate::lit!("de")])], false, false, "context.getIn")?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, add(&crate::lit!("match "), &(method_call(v_context, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "context.get")?))?);
    }
    return Ok(add(&add(&crate::lit!("Eingabe nicht korrekt, benötigt "), &string_of(&*v_t_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_16 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:35#de_errors_errors_value_lambda_16
pub fn p_de_errors_errors_value_lambda_16(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_16(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of((method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("patternError"), crate::lit!("de")])], false, false, "context.getIn")?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, add(&crate::lit!("match "), &(method_call(v_context, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "context.get")?))?);
    }
    return Ok(add(&add(&crate::lit!("Eingabe nicht korrekt, benötigt "), &string_of(&*v_t_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_17 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_17(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_17(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_r_2 = crate::rt::Lv::of(p_typeToString_typeToString(&[], &[(method_call(v_context, &crate::lit!("get"), &[crate::lit!("type")], false, false, "context.get")?)])?);
    let mut v_called_3 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("get"), &[crate::lit!("actual")], false, false, "context.get")?);
    return Ok(add(&add(&add(&add(&crate::lit!("Falscher Typ, erwartet "), &string_of(&*v_r_2)?)?, &crate::lit!(" aber ist "))?, &string_of(&*v_called_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_17 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:36#de_errors_errors_value_lambda_17
pub fn p_de_errors_errors_value_lambda_17(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_17(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::of(p_typeToString_typeToString(&[], &[(method_call(v_context, &crate::lit!("get"), &[crate::lit!("type")], false, false, "context.get")?)])?);
    let mut v_called_3 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("get"), &[crate::lit!("actual")], false, false, "context.get")?);
    return Ok(add(&add(&add(&add(&crate::lit!("Falscher Typ, erwartet "), &string_of(&*v_r_2)?)?, &crate::lit!(" aber ist "))?, &string_of(&*v_called_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_18 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_18(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_18(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Muss min. "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("minContains")], false, false, "context.get")?))?)?, &crate::lit!(" mal das spezifizierte Element enthalten."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_18 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:39#de_errors_errors_value_lambda_18
pub fn p_de_errors_errors_value_lambda_18(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_18(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Muss min. "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("minContains")], false, false, "context.get")?))?)?, &crate::lit!(" mal das spezifizierte Element enthalten."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_errors_errors_value_lambda_19 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_errors_errors_value_lambda_19(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_errors_errors_value_lambda_19(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Darf max. "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("maxContains")], false, false, "context.get")?))?)?, &crate::lit!(" mal das spezifizierte Element enthalten."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_errors_errors_value_lambda_19 (packages/dictionary/src/de/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/errors.ts:40#de_errors_errors_value_lambda_19
pub fn p_de_errors_errors_value_lambda_19(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_errors_errors_value_lambda_19(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Darf max. "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("maxContains")], false, false, "context.get")?))?)?, &crate::lit!(" mal das spezifizierte Element enthalten."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_labels_labels_value_lambda_20 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_labels_labels_value_lambda_20(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_labels_labels_value_lambda_20(bound, a_0, a_1)); }
    let v_context: &V = a_0;
    let v_locale: &V = a_1;
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Neues Element"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_labels_labels_value_lambda_20 (packages/dictionary/src/de/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/labels.ts:12#de_labels_labels_value_lambda_20
pub fn p_de_labels_labels_value_lambda_20(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_labels_labels_value_lambda_20(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let v_locale = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Neues Element"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_labels_labels_value_lambda_21 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_labels_labels_value_lambda_21(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_labels_labels_value_lambda_21(bound, a_0, a_1)); }
    let v_context: &V = a_0;
    let v_locale: &V = a_1;
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Lösche Element"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_labels_labels_value_lambda_21 (packages/dictionary/src/de/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/labels.ts:16#de_labels_labels_value_lambda_21
pub fn p_de_labels_labels_value_lambda_21(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_labels_labels_value_lambda_21(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let v_locale = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Lösche Element"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of de_labels_labels_value_lambda_22 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_de_labels_labels_value_lambda_22(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_de_labels_labels_value_lambda_22(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Verschiebe zur "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("nextIndex")], false, false, "context.get")?))?)?, &crate::lit!(". Position"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// de_labels_labels_value_lambda_22 (packages/dictionary/src/de/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/de/labels.ts:25#de_labels_labels_value_lambda_22
pub fn p_de_labels_labels_value_lambda_22(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_de_labels_labels_value_lambda_22(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Verschiebe zur "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("nextIndex")], false, false, "context.get")?))?)?, &crate::lit!(". Position"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_dnd_dnd_value_lambda_23 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_dnd_dnd_value_lambda_23(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_dnd_dnd_value_lambda_23(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("en")])], false, false, "context.getIn")?);
    return Ok(add(&crate::lit!("Add new "), &(if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("block") }))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_dnd_dnd_value_lambda_23 (packages/dictionary/src/en/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:3#en_dnd_dnd_value_lambda_23
pub fn p_en_dnd_dnd_value_lambda_23(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_dnd_dnd_value_lambda_23(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("en")])], false, false, "context.getIn")?);
    return Ok(add(&crate::lit!("Add new "), &(if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("block") }))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_dnd_dnd_value_lambda_24 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_dnd_dnd_value_lambda_24(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_dnd_dnd_value_lambda_24(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("en")])], false, false, "context.getIn")?);
    return Ok(add(&add(&crate::lit!("Add a "), &(if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("block") }))?, &crate::lit!("!"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_dnd_dnd_value_lambda_24 (packages/dictionary/src/en/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:4#en_dnd_dnd_value_lambda_24
pub fn p_en_dnd_dnd_value_lambda_24(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_dnd_dnd_value_lambda_24(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("en")])], false, false, "context.getIn")?);
    return Ok(add(&add(&crate::lit!("Add a "), &(if (truthy(&*v_called_1)) { v_called_1.clone() } else { crate::lit!("block") }))?, &crate::lit!("!"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_25 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_25(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_25(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Expected value is: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("const")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_25 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:22#en_errors_errors_value_lambda_25
pub fn p_en_errors_errors_value_lambda_25(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_25(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Expected value is: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("const")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_26 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_26(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_26(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Please choose a valid entry, one of: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("enum")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_26 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:23#en_errors_errors_value_lambda_26
pub fn p_en_errors_errors_value_lambda_26(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_26(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Please choose a valid entry, one of: "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("enum")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_27 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_27(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_27(bound)); }
    return Ok(crate::lit!("Please choose a valid entry."));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_27 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:25#en_errors_errors_value_lambda_27
pub fn p_en_errors_errors_value_lambda_27(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_27(bound);
        }
    }
    return Ok(crate::lit!("Please choose a valid entry."));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_28 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_28(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_28(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_6, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_t_5, add(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?), &n(1.0_f64))?);
        } else {
            crate::rt::put_v(&mut *v_t_5, crate::lit!("-"));
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    return Ok(add(&add(&crate::lit!("Min. Length: "), &string_of(&*v_t_6)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_28 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:28#en_errors_errors_value_lambda_28
pub fn p_en_errors_errors_value_lambda_28(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_28(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_6, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_t_5, add(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?), &n(1.0_f64))?);
        } else {
            crate::rt::put_v(&mut *v_t_5, crate::lit!("-"));
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    return Ok(add(&add(&crate::lit!("Min. Length: "), &string_of(&*v_t_6)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_29 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_29(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_29(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_9, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_called_4, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?);
            crate::rt::put_v(&mut *v_t_8, (match (&*v_called_4,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_4, &n(1.0_f64))? }));
        } else {
            if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?)))) {
                crate::rt::put_v(&mut *v_called_6, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?);
                crate::rt::put_v(&mut *v_t_7, (match (&*v_called_6,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_6, &n(1.0_f64))? }));
            } else {
                crate::rt::put_v(&mut *v_t_7, crate::lit!("-"));
            }
            crate::rt::put_v(&mut *v_t_8, v_t_7.clone());
        }
        crate::rt::put_v(&mut *v_t_9, v_t_8.clone());
    }
    return Ok(add(&add(&crate::lit!("Max. Length: "), &string_of(&*v_t_9)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_29 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:29#en_errors_errors_value_lambda_29
pub fn p_en_errors_errors_value_lambda_29(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_29(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?)))) {
        crate::rt::put_v(&mut *v_t_9, (method_call(v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?));
    } else {
        if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?)))) {
            crate::rt::put_v(&mut *v_called_4, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?);
            crate::rt::put_v(&mut *v_t_8, (match (&*v_called_4,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_4, &n(1.0_f64))? }));
        } else {
            if truthy(&not(&is_undefined(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?)))) {
                crate::rt::put_v(&mut *v_called_6, method_call(v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?);
                crate::rt::put_v(&mut *v_t_7, (match (&*v_called_6,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_6, &n(1.0_f64))? }));
            } else {
                crate::rt::put_v(&mut *v_t_7, crate::lit!("-"));
            }
            crate::rt::put_v(&mut *v_t_8, v_t_7.clone());
        }
        crate::rt::put_v(&mut *v_t_9, v_t_8.clone());
    }
    return Ok(add(&add(&crate::lit!("Max. Length: "), &string_of(&*v_t_9)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_30 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_30(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_30(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Must be multiple of "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_30 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:34#en_errors_errors_value_lambda_30
pub fn p_en_errors_errors_value_lambda_30(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_30(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Must be multiple of "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "context.get")?))?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_31 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_31(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_31(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_t_3 = crate::rt::Lv::of((method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("patternError"), crate::lit!("en")])], false, false, "context.getIn")?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, add(&crate::lit!("match "), &(method_call(v_context, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "context.get")?))?);
    }
    return Ok(add(&add(&crate::lit!("Input is invalid, must "), &string_of(&*v_t_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_31 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:35#en_errors_errors_value_lambda_31
pub fn p_en_errors_errors_value_lambda_31(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_31(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of((method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("patternError"), crate::lit!("en")])], false, false, "context.getIn")?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, add(&crate::lit!("match "), &(method_call(v_context, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "context.get")?))?);
    }
    return Ok(add(&add(&crate::lit!("Input is invalid, must "), &string_of(&*v_t_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_32 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_32(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_32(bound, a_0)); }
    let v_context: &V = a_0;
    let mut v_r_2 = crate::rt::Lv::of(p_typeToString_typeToString(&[], &[(method_call(v_context, &crate::lit!("get"), &[crate::lit!("type")], false, false, "context.get")?)])?);
    let mut v_called_3 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("get"), &[crate::lit!("actual")], false, false, "context.get")?);
    return Ok(add(&add(&add(&add(&crate::lit!("Wrong type, expected "), &string_of(&*v_r_2)?)?, &crate::lit!(" and got "))?, &string_of(&*v_called_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_32 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:36#en_errors_errors_value_lambda_32
pub fn p_en_errors_errors_value_lambda_32(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_32(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::of(p_typeToString_typeToString(&[], &[(method_call(v_context, &crate::lit!("get"), &[crate::lit!("type")], false, false, "context.get")?)])?);
    let mut v_called_3 = crate::rt::Lv::of(method_call(v_context, &crate::lit!("get"), &[crate::lit!("actual")], false, false, "context.get")?);
    return Ok(add(&add(&add(&add(&crate::lit!("Wrong type, expected "), &string_of(&*v_r_2)?)?, &crate::lit!(" and got "))?, &string_of(&*v_called_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_33 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_33(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_33(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Must have at least "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("minContains")], false, false, "context.get")?))?)?, &crate::lit!(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_33 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:39#en_errors_errors_value_lambda_33
pub fn p_en_errors_errors_value_lambda_33(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_33(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Must have at least "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("minContains")], false, false, "context.get")?))?)?, &crate::lit!(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_errors_errors_value_lambda_34 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_errors_errors_value_lambda_34(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_errors_errors_value_lambda_34(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Must have at max. "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("maxContains")], false, false, "context.get")?))?)?, &crate::lit!(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_errors_errors_value_lambda_34 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:40#en_errors_errors_value_lambda_34
pub fn p_en_errors_errors_value_lambda_34(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_errors_errors_value_lambda_34(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Must have at max. "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("maxContains")], false, false, "context.get")?))?)?, &crate::lit!(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_labels_labels_value_lambda_35 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_labels_labels_value_lambda_35(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_labels_labels_value_lambda_35(bound, a_0, a_1)); }
    let v_context: &V = a_0;
    let v_locale: &V = a_1;
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Add item"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_labels_labels_value_lambda_35 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:12#en_labels_labels_value_lambda_35
pub fn p_en_labels_labels_value_lambda_35(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_labels_labels_value_lambda_35(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let v_locale = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("add")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Add item"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_labels_labels_value_lambda_36 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_labels_labels_value_lambda_36(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_labels_labels_value_lambda_36(bound, a_0, a_1)); }
    let v_context: &V = a_0;
    let v_locale: &V = a_1;
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Remove item"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_labels_labels_value_lambda_36 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:16#en_labels_labels_value_lambda_36
pub fn p_en_labels_labels_value_lambda_36(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_labels_labels_value_lambda_36(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    let v_locale = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
    }
    if (truthy(&*v_opt_2)) {
        if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (method_call(v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), (*v_locale).clone(), crate::lit!("remove")])], true, false, "context?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    } else {
        crate::rt::put_v(&mut *v_t_5, crate::lit!("Remove item"));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of en_labels_labels_value_lambda_37 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_en_labels_labels_value_lambda_37(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_en_labels_labels_value_lambda_37(bound, a_0)); }
    let v_context: &V = a_0;
    return Ok(add(&add(&crate::lit!("Move to "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("nextIndex")], false, false, "context.get")?))?)?, &crate::lit!(". position"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// en_labels_labels_value_lambda_37 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:25#en_labels_labels_value_lambda_37
pub fn p_en_labels_labels_value_lambda_37(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_en_labels_labels_value_lambda_37(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_context = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&crate::lit!("Move to "), &string_of(&(method_call(v_context, &crate::lit!("get"), &[crate::lit!("nextIndex")], false, false, "context.get")?))?)?, &crate::lit!(". position"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "typeToString_typeToString" => Some((p_typeToString_typeToString as ProcFn, &["type"])),
        "de_dnd_dnd_value" => Some((p_de_dnd_dnd_value as ProcFn, &[])),
        "de_errors_errors_value" => Some((p_de_errors_errors_value as ProcFn, &[])),
        "de_formats_formats_value" => Some((p_de_formats_formats_value as ProcFn, &[])),
        "de_labels_labels_value" => Some((p_de_labels_labels_value as ProcFn, &[])),
        "de_pagination_pagination_value" => Some((p_de_pagination_pagination_value as ProcFn, &[])),
        "de_richText_richText_value" => Some((p_de_richText_richText_value as ProcFn, &[])),
        "en_dnd_dnd_value" => Some((p_en_dnd_dnd_value as ProcFn, &[])),
        "en_errors_errors_value" => Some((p_en_errors_errors_value as ProcFn, &[])),
        "en_formats_formats_value" => Some((p_en_formats_formats_value as ProcFn, &[])),
        "en_labels_labels_value" => Some((p_en_labels_labels_value as ProcFn, &[])),
        "en_pagination_pagination_value" => Some((p_en_pagination_pagination_value as ProcFn, &[])),
        "en_richText_richText_value" => Some((p_en_richText_richText_value as ProcFn, &[])),
        "de_dnd_dnd_value_lambda_8" => Some((p_de_dnd_dnd_value_lambda_8 as ProcFn, &["context"])),
        "de_dnd_dnd_value_lambda_9" => Some((p_de_dnd_dnd_value_lambda_9 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_10" => Some((p_de_errors_errors_value_lambda_10 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_11" => Some((p_de_errors_errors_value_lambda_11 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_12" => Some((p_de_errors_errors_value_lambda_12 as ProcFn, &[])),
        "de_errors_errors_value_lambda_13" => Some((p_de_errors_errors_value_lambda_13 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_14" => Some((p_de_errors_errors_value_lambda_14 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_15" => Some((p_de_errors_errors_value_lambda_15 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_16" => Some((p_de_errors_errors_value_lambda_16 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_17" => Some((p_de_errors_errors_value_lambda_17 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_18" => Some((p_de_errors_errors_value_lambda_18 as ProcFn, &["context"])),
        "de_errors_errors_value_lambda_19" => Some((p_de_errors_errors_value_lambda_19 as ProcFn, &["context"])),
        "de_labels_labels_value_lambda_20" => Some((p_de_labels_labels_value_lambda_20 as ProcFn, &["context", "locale"])),
        "de_labels_labels_value_lambda_21" => Some((p_de_labels_labels_value_lambda_21 as ProcFn, &["context", "locale"])),
        "de_labels_labels_value_lambda_22" => Some((p_de_labels_labels_value_lambda_22 as ProcFn, &["context"])),
        "en_dnd_dnd_value_lambda_23" => Some((p_en_dnd_dnd_value_lambda_23 as ProcFn, &["context"])),
        "en_dnd_dnd_value_lambda_24" => Some((p_en_dnd_dnd_value_lambda_24 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_25" => Some((p_en_errors_errors_value_lambda_25 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_26" => Some((p_en_errors_errors_value_lambda_26 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_27" => Some((p_en_errors_errors_value_lambda_27 as ProcFn, &[])),
        "en_errors_errors_value_lambda_28" => Some((p_en_errors_errors_value_lambda_28 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_29" => Some((p_en_errors_errors_value_lambda_29 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_30" => Some((p_en_errors_errors_value_lambda_30 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_31" => Some((p_en_errors_errors_value_lambda_31 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_32" => Some((p_en_errors_errors_value_lambda_32 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_33" => Some((p_en_errors_errors_value_lambda_33 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_34" => Some((p_en_errors_errors_value_lambda_34 as ProcFn, &["context"])),
        "en_labels_labels_value_lambda_35" => Some((p_en_labels_labels_value_lambda_35 as ProcFn, &["context", "locale"])),
        "en_labels_labels_value_lambda_36" => Some((p_en_labels_labels_value_lambda_36 as ProcFn, &["context", "locale"])),
        "en_labels_labels_value_lambda_37" => Some((p_en_labels_labels_value_lambda_37 as ProcFn, &["context"])),
        _ => None,
    }
}



/// the error boundary handler (static getDerivedStateFromError) of a React class component, by its model id
pub fn react_error_handler(id: &str) -> Option<ProcFn> {
    match id {

        _ => None,
    }
}

/// the library's module top levels (biz:init: a mixin onto a class's prototype, caches), run once, in module order,
/// whether class instances and prototypes cross the bridge live
pub const LIVE_OBJECTS: bool = false;

/// before anything else is called
pub fn init_library() -> Result<(), V> {
    library_init(&[])
}

/// one module's top level, run when the face loads that module
pub fn init_module(module: &str) -> Result<(), V> {
    match module {

        _ => Ok(()),
    }
}

/// every class by its model id
pub fn class(id: &str) -> Option<std::rc::Rc<Class>> {
    match id {

        _ => None,
    }
}
