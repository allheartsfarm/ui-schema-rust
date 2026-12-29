// ao patch (material-icon-subset): with the `icon-subset` feature, the Material Symbols faces built into the binary
// keep only the glyphs the app names in EGUI_MATERIAL3_ICONS (comma or space separated symbol names, `_rtl` names,
// or `U+E5CD` codepoints) plus every symbol this crate's own widgets draw (found in its source). Without the variable
// the faces are copied whole. A face this reader can't subset (not plain TrueType outlines) is copied whole.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;

type R<T = ()> = Result<T, Box<dyn Error>>;

pub const ICONS_ENV: &str = "EGUI_MATERIAL3_ICONS";

/// The faces `fonts.rs` builds in, by style feature (`None` = always).
const FACES: &[(&str, Option<&str>)] = &[
    ("MaterialSymbolsOutlined-Fill0.ttf", None),
    ("MaterialSymbolsOutlined-Fill1.ttf", None),
    ("MaterialSymbolsRounded-Fill0.ttf", Some("CARGO_FEATURE_SYMBOLS_ROUNDED")),
    ("MaterialSymbolsRounded-Fill1.ttf", Some("CARGO_FEATURE_SYMBOLS_ROUNDED")),
    ("MaterialSymbolsSharp-Fill0.ttf", Some("CARGO_FEATURE_SYMBOLS_SHARP")),
    ("MaterialSymbolsSharp-Fill1.ttf", Some("CARGO_FEATURE_SYMBOLS_SHARP")),
];

pub fn run(manifest_dir: &str, out_dir: &str) -> R {
    println!("cargo:rerun-if-env-changed={ICONS_ENV}");
    let root = Path::new(manifest_dir);
    let fonts = root.join("resources/fonts");
    let out = Path::new(out_dir).join("icon_subset");
    fs::create_dir_all(&out)?;
    let keep = match env::var(ICONS_ENV) {
        Ok(list) if !list.trim().is_empty() => {
            let names = symbol_names(&fs::read_to_string(root.join("src/material_symbol/codepoints.rs"))?);
            let mut keep = BTreeSet::new();
            for word in list.split(|c: char| c == ',' || c.is_whitespace()).filter(|w| !w.is_empty()) {
                match codepoint_of(word, &names) {
                    Some(c) => { keep.insert(c); }
                    None => println!("cargo:warning={ICONS_ENV}: no Material Symbol named {word:?}"),
                }
            }
            own_symbols(&root.join("src"), &names, &mut keep)?;
            Some(keep)
        }
        _ => None,
    };
    for (face, feature) in FACES {
        if feature.is_some_and(|f| env::var(f).is_err()) { continue; }
        let data = fs::read(fonts.join(face))?;
        let made = match &keep { Some(k) => subset(&data, k).unwrap_or(data), None => data };
        fs::write(out.join(face), made)?;
    }
    Ok(())
}

/// name -> codepoint from the generated table (`/// `name``, then `pub const X: char = '\u{e5cd}';`), plus the
/// ICON_* constant names so constants named in the crate's own code count too.
fn symbol_names(table: &str) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    let mut doc: Option<String> = None;
    for line in table.lines() {
        let line = line.trim();
        if let Some(n) = line.strip_prefix("/// `").and_then(|r| r.strip_suffix('`')) { doc = Some(n.to_owned()); continue; }
        if let Some(rest) = line.strip_prefix("pub const ") {
            if let (Some((konst, _)), Some(hex)) = (rest.split_once(':'), rest.split("'\\u{").nth(1).and_then(|h| h.split('}').next())) {
                if let Ok(c) = u32::from_str_radix(hex, 16) {
                    out.insert(konst.trim().to_owned(), c);
                    if let Some(n) = doc.take() { out.insert(n, c); }
                }
            }
        }
    }
    // the alias list at the end: ("name", ICON_X)
    for line in table.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("(\"") {
            if let Some((name, konst)) = rest.split_once("\", ") {
                let konst = konst.trim_end_matches("),").trim_end_matches(')');
                if let Some(&c) = out.get(konst) { out.entry(name.to_owned()).or_insert(c); }
            }
        }
    }
    out
}

fn codepoint_of(word: &str, names: &BTreeMap<String, u32>) -> Option<u32> {
    if let Some(hex) = word.strip_prefix("U+").or_else(|| word.strip_prefix("u+")) { return u32::from_str_radix(hex, 16).ok(); }
    if let Some(&c) = names.get(word) { return Some(c); }
    if let Some(&c) = word.strip_suffix("_rtl").and_then(|w| names.get(w)) { return Some(c); }
    let mut cs = word.chars();
    match (cs.next(), cs.next()) { (Some(c), None) => Some(c as u32), _ => None }
}

/// Every symbol the crate's own widgets can draw: ICON_* constants and string literals that are symbol names, in
/// source outside the symbol table and tests.
fn own_symbols(dir: &Path, names: &BTreeMap<String, u32>, keep: &mut BTreeSet<u32>) -> R {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let file = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if file != "material_symbol" && file != "tests" { own_symbols(&path, names, keep)?; }
            continue;
        }
        if !file.ends_with(".rs") || file == "tests.rs" || file == "material_symbol.rs" { continue; }
        let text = fs::read_to_string(&path)?;
        let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
        for w in words { if w.starts_with("ICON_") { if let Some(&c) = names.get(w) { keep.insert(c); } } }
        for (i, quoted) in text.split('"').enumerate() {
            if i % 2 == 1 { if let Some(&c) = names.get(quoted) { keep.insert(c); } }
        }
    }
    Ok(())
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> { Some(u16::from_be_bytes(d.get(o..o + 2)?.try_into().ok()?)) }
fn u32_at(d: &[u8], o: usize) -> Option<u32> { Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?)) }

fn tables(d: &[u8]) -> Option<BTreeMap<[u8; 4], &[u8]>> {
    let n = u16_at(d, 4)? as usize;
    let mut out = BTreeMap::new();
    for i in 0..n {
        let r = 12 + 16 * i;
        let tag: [u8; 4] = d.get(r..r + 4)?.try_into().ok()?;
        let (off, len) = (u32_at(d, r + 8)? as usize, u32_at(d, r + 12)? as usize);
        out.insert(tag, d.get(off..off + len)?);
    }
    Some(out)
}

/// codepoint -> glyph from a format 12 (or else format 4) cmap subtable
fn cmap_map(cmap: &[u8]) -> Option<BTreeMap<u32, u16>> {
    let n = u16_at(cmap, 2)? as usize;
    let mut four = None;
    for i in 0..n {
        let off = u32_at(cmap, 4 + 8 * i + 4)? as usize;
        match u16_at(cmap, off)? {
            12 => {
                let groups = u32_at(cmap, off + 12)? as usize;
                let mut out = BTreeMap::new();
                for g in 0..groups {
                    let r = off + 16 + 12 * g;
                    let (start, end, glyph) = (u32_at(cmap, r)?, u32_at(cmap, r + 4)?, u32_at(cmap, r + 8)?);
                    for c in start..=end { out.insert(c, (glyph + c - start) as u16); }
                }
                return Some(out);
            }
            4 => four = Some(off),
            _ => {}
        }
    }
    let off = four?;
    let segs = u16_at(cmap, off + 6)? as usize / 2;
    let (ends, starts, deltas, ranges) = (off + 14, off + 16 + 2 * segs, off + 16 + 4 * segs, off + 16 + 6 * segs);
    let mut out = BTreeMap::new();
    for s in 0..segs {
        let (end, start, delta, range) = (u16_at(cmap, ends + 2 * s)?, u16_at(cmap, starts + 2 * s)?, u16_at(cmap, deltas + 2 * s)?, u16_at(cmap, ranges + 2 * s)?);
        if start == 0xFFFF { continue; }
        for c in start..=end {
            let g = if range == 0 { c.wrapping_add(delta) } else {
                let at = ranges + 2 * s + range as usize + 2 * (c - start) as usize;
                match u16_at(cmap, at)? { 0 => 0, g => g.wrapping_add(delta) }
            };
            if g != 0 { out.insert(c as u32, g); }
        }
    }
    Some(out)
}

/// A copy of a TrueType face holding only glyph 0 and the glyphs of `keep`, renumbered, with a format 12 cmap and no
/// glyph names. None when the face isn't plain TrueType outlines without composite glyphs.
fn subset(d: &[u8], keep: &BTreeSet<u32>) -> Option<Vec<u8>> {
    let t = tables(d)?;
    for tag in [b"CFF ", b"CFF2", b"gvar", b"GSUB", b"GPOS", b"morx", b"COLR", b"CBDT", b"sbix"] { if t.contains_key(tag) { return None; } }
    let (head, maxp, hhea, hmtx, loca, glyf, cmap) = (t.get(b"head")?, t.get(b"maxp")?, t.get(b"hhea")?, t.get(b"hmtx")?, t.get(b"loca")?, t.get(b"glyf")?, t.get(b"cmap")?);
    let long = u16_at(head, 50)? == 1;
    let count = u16_at(maxp, 4)? as usize;
    let metrics = u16_at(hhea, 34)? as usize;
    let at = |g: usize| -> Option<usize> { if long { Some(u32_at(loca, 4 * g)? as usize) } else { Some(u16_at(loca, 2 * g)? as usize * 2) } };
    let map = cmap_map(cmap)?;
    let mut olds = vec![0u16];
    let mut chars: Vec<(u32, u16)> = Vec::new();
    for &c in keep {
        let Some(&g) = map.get(&c) else { continue };
        let new = match olds.iter().position(|&o| o == g) { Some(i) => i, None => { olds.push(g); olds.len() - 1 } };
        chars.push((c, new as u16));
    }
    let mut new_glyf = Vec::new();
    let mut new_loca = Vec::new();
    let mut new_hmtx = Vec::new();
    for &g in &olds {
        let g = g as usize;
        if g >= count { return None; }
        let (s, e) = (at(g)?, at(g + 1)?);
        let body = glyf.get(s..e)?;
        if body.len() >= 2 && (u16_at(body, 0)? as i16) < 0 { return None; } // composite
        new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
        new_glyf.extend_from_slice(body);
        while new_glyf.len() % 4 != 0 { new_glyf.push(0); }
        let m = g.min(metrics - 1);
        new_hmtx.extend_from_slice(hmtx.get(4 * m..4 * m + 2)?);
        let lsb = if g < metrics { hmtx.get(4 * g + 2..4 * g + 4)? } else { hmtx.get(4 * metrics + 2 * (g - metrics)..4 * metrics + 2 * (g - metrics) + 2)? };
        new_hmtx.extend_from_slice(lsb);
    }
    new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
    // cmap: one format 12 subtable under (0,4) and (3,10)
    let mut groups: Vec<(u32, u32, u32)> = Vec::new();
    for &(c, g) in &chars {
        match groups.last_mut() { Some(l) if l.1 + 1 == c && l.2 + (c - l.0) == g as u32 => l.1 = c, _ => groups.push((c, c, g as u32)) }
    }
    let mut sub = Vec::new();
    sub.extend_from_slice(&12u16.to_be_bytes());
    sub.extend_from_slice(&0u16.to_be_bytes());
    sub.extend_from_slice(&((16 + 12 * groups.len()) as u32).to_be_bytes());
    sub.extend_from_slice(&0u32.to_be_bytes());
    sub.extend_from_slice(&(groups.len() as u32).to_be_bytes());
    for (s, e, g) in &groups { for v in [s, e, g] { sub.extend_from_slice(&v.to_be_bytes()); } }
    let mut new_cmap = Vec::new();
    for v in [0u16, 2] { new_cmap.extend_from_slice(&v.to_be_bytes()); }
    for (p, e) in [(0u16, 4u16), (3, 10)] {
        new_cmap.extend_from_slice(&p.to_be_bytes());
        new_cmap.extend_from_slice(&e.to_be_bytes());
        new_cmap.extend_from_slice(&20u32.to_be_bytes());
    }
    new_cmap.extend_from_slice(&sub);
    let n = olds.len() as u16;
    let mut new_head = head.to_vec();
    new_head[8..12].copy_from_slice(&[0; 4]);
    new_head[50..52].copy_from_slice(&1u16.to_be_bytes());
    let mut new_maxp = maxp.to_vec();
    new_maxp[4..6].copy_from_slice(&n.to_be_bytes());
    let mut new_hhea = hhea.to_vec();
    new_hhea[34..36].copy_from_slice(&n.to_be_bytes());
    let mut post = vec![0, 3, 0, 0];
    post.extend_from_slice(t.get(b"post")?.get(4..32)?);
    let mut out_tables: BTreeMap<[u8; 4], Vec<u8>> = t.iter().map(|(k, v)| (*k, v.to_vec())).collect();
    out_tables.remove(b"hdmx");
    out_tables.remove(b"LTSH");
    out_tables.remove(b"VDMX");
    out_tables.remove(b"kern");
    for (k, v) in [(*b"head", new_head), (*b"maxp", new_maxp), (*b"hhea", new_hhea), (*b"hmtx", new_hmtx), (*b"loca", new_loca), (*b"glyf", new_glyf), (*b"cmap", new_cmap), (*b"post", post)] { out_tables.insert(k, v); }
    Some(write_font(u32_at(d, 0)?, &out_tables))
}

fn checksum(b: &[u8]) -> u32 {
    let mut sum = 0u32;
    for c in b.chunks(4) { let mut w = [0u8; 4]; w[..c.len()].copy_from_slice(c); sum = sum.wrapping_add(u32::from_be_bytes(w)); }
    sum
}

fn write_font(version: u32, t: &BTreeMap<[u8; 4], Vec<u8>>) -> Vec<u8> {
    let n = t.len() as u16;
    let mut pow = 1u16; let mut log = 0u16;
    while pow * 2 <= n { pow *= 2; log += 1; }
    let mut out = Vec::new();
    out.extend_from_slice(&version.to_be_bytes());
    for v in [n, pow * 16, log, n * 16 - pow * 16] { out.extend_from_slice(&v.to_be_bytes()); }
    let mut off = 12 + 16 * t.len();
    let mut body = Vec::new();
    let mut head_at = 0;
    for (tag, data) in t {
        if tag == b"head" { head_at = off + 8; }
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum(data).to_be_bytes());
        out.extend_from_slice(&(off as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        body.extend_from_slice(data);
        while body.len() % 4 != 0 { body.push(0); }
        off = 12 + 16 * t.len() + body.len();
    }
    out.extend_from_slice(&body);
    let adjust = 0xB1B0AFBAu32.wrapping_sub(checksum(&out));
    out[head_at..head_at + 4].copy_from_slice(&adjust.to_be_bytes());
    out
}
