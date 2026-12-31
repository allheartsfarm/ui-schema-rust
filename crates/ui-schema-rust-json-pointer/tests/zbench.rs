mod support;
use support::*;
#[test]
fn zbench() {
    for size in [200usize, 1000] {
        let names: Vec<String> = (0..size).map(|i| format!("f{i}")).collect();
        let data = obj(names.iter().map(|k| (k.as_str(), obj(vec![("v", s("x"))]))).collect());
        let p = s(&format!("/f{}/v", size / 2));
        for (label, on) in [("ours", false), ("jsonptr incl. conversion", true)] {
            if on { std::env::set_var("CRATE", "1") } else { std::env::remove_var("CRATE") }
            let t0 = std::time::Instant::now();
            for _ in 0..1000 { let r = call("resolvePointer_resolvePointer", &[p.clone(), data.clone()]).ok().unwrap(); assert!(matches!(r, V::Str(_))); }
            println!("BENCH {size} fields {label}: {:.2} us per resolve", t0.elapsed().as_secs_f64() * 1e3);
        }
    }
}
