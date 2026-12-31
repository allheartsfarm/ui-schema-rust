mod support;
use support::*;
#[test]
fn zbench() {
    for size in [200usize, 1000] {
        let names: Vec<String> = (0..size).map(|i| format!("f{i}")).collect();
        let props = obj(names.iter().map(|k| (k.as_str(), obj(vec![("type", s("string")), ("minLength", n(1.0))]))).collect());
        let schema_js = obj(vec![("type", s("object")), ("properties", props)]);
        let schema = call("createMap_createOrderedMap", &[schema_js]).ok().unwrap();
        let data = call("createMap_createOrderedMap", &[obj(names.iter().map(|k| (k.as_str(), s("x"))).collect())]).ok().unwrap();
        let v = call("Validator_Validator", &[module_value("StandardValidators_standardValidators_value").ok().unwrap()]).ok().unwrap();
        let reps = 5;
        let t0 = std::time::Instant::now();
        let r = method_of(&v, "validate", &[schema.clone(), data.clone()], false).ok().unwrap(); assert!(matches!(get_key(&r, &s("valid"), false), Ok(V::Bool(true))));
        let first = t0.elapsed().as_secs_f64() * 1e3;
        let datas: Vec<V> = (0..reps).map(|i| call("createMap_createOrderedMap", &[obj(names.iter().map(|k| (k.as_str(), s(&format!("x{i}")))).collect())]).ok().unwrap()).collect();
        let t0 = std::time::Instant::now();
        for d in &datas { let r = method_of(&v, "validate", &[schema.clone(), d.clone()], false).ok().unwrap(); assert!(matches!(get_key(&r, &s("valid"), false), Ok(V::Bool(true)))); }
        let ours = t0.elapsed().as_secs_f64() * 1e3 / reps as f64;
        let t0 = std::time::Instant::now();
        let s2 = call("createMap_createOrderedMap", &[obj(vec![("type", s("object")), ("properties", obj(names.iter().map(|k| (k.as_str(), obj(vec![("type", s("string")), ("minLength", n(2.0))]))).collect()))])]).ok().unwrap();
        let _ = method_of(&v, "validate", &[s2, data.clone()], false).ok().unwrap();
        let ours_new = t0.elapsed().as_secs_f64() * 1e3;
        let t0 = std::time::Instant::now();
        for _ in 0..reps { let _ = to_sj(&schema); let _ = to_sj(&data); }
        let conv = t0.elapsed().as_secs_f64() * 1e3 / reps as f64;
        let t0 = std::time::Instant::now();
        let (sj, dj) = (to_sj(&schema), to_sj(&data));
        for _ in 0..reps { let vd = jsonschema::validator_for(&sj).unwrap(); assert!(vd.is_valid(&dj)); }
        let fresh = t0.elapsed().as_secs_f64() * 1e3 / reps as f64;
        let vd = jsonschema::validator_for(&sj).unwrap();
        let t0 = std::time::Instant::now();
        for _ in 0..reps { let _ = to_sj(&data); assert!(vd.is_valid(&dj)); }
        let recheck = t0.elapsed().as_secs_f64() * 1e3 / reps as f64;
        let t0 = std::time::Instant::now();
        for _ in 0..reps { let _ = to_sj(&data); }
        let dconv = t0.elapsed().as_secs_f64() * 1e3 / reps as f64;
        println!("BENCH {size} fields: ours first check {first:.2} ms, new schema {ours_new:.2} ms, recheck changed data {ours:.2} ms | crate: convert schema+data {conv:.2} ms, new schema check {fresh:.2} ms, recheck (data convert {dconv:.2} + check) {recheck:.2} ms");
    }
}
