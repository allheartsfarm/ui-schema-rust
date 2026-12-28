// Reapply after a screen host regeneration. Only the host's initial data conversion
// changes. createOrdered itself must retain Immutable's keyed collection semantics.
import {readFileSync, writeFileSync} from 'node:fs'
const file = new URL('../crates/ui-schema-rust-form/src/model.rs', import.meta.url)
const model = readFileSync(file,'utf8')
const start = model.indexOf('pub fn p_ao_screen_host_src_index_Screen_lambda_1(')
const end = model.indexOf('\n}',start)
const body = model.slice(start,end)
const replacement = `    v_r_2 = match v_t_1 {
        V::Arr(_) | V::Obj(_) => p_createMap_createOrdered(&[], &[v_t_1.clone()])?,
        V::Undef | V::Null => {
            let schema = member(&v_screen, &crate::lit!("schema"))?;
            let kind = member(&schema, &crate::lit!("type"))?;
            match &kind {
                V::Str(t) if &**t == "boolean" => {
                    match member(&schema, &crate::lit!("default"))? {
                        V::Bool(value) => V::Bool(value),
                        _ => V::Bool(false),
                    }
                }
                _ => p_createMap_createOrdered(&[], &[obj(vec![])])?,
            }
        }
        _ => v_t_1.clone(),
    };`
if (!body.includes(replacement)) {
    const before = body.match(/^    v_r_2 = p_createMap_createOrdered\(.*v_t_1\.clone\(\).*;$/m)
    if (start < 0 || !before || !body.includes('v_t_1 = member(&v_screen, &crate::lit!("data"))?;'))
        throw Error('Screen initialization changed. Review its new data conversion.')
    writeFileSync(file, model.slice(0,start)+body.replace(before[0],replacement)+model.slice(end))
}
