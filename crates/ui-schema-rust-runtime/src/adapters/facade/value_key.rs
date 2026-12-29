// Language recipe: a source language's value equality as a key a target hash map can use (project rule, Dec 28 2026: abstract
// across any library). The source side answers ValueEq: its own rule for plain values (JavaScript: SameValueZero) and,
// for a library with value semantics, equality through the library's own kinds. Nothing here names a library.
use std::hash::{Hash, Hasher};

pub trait ValueEq {
    /// equal values must give equal hashes; a value with no stable content (an object by identity) hashes its identity
    fn value_hash(&self) -> u64;
    fn value_eq(&self, other: &Self) -> bool;
    /// one bit from the content, agreeing with value_eq (equal values, same bit); !0 when there is no cheap one
    fn value_bit(&self) -> u64 { !0 }
}
impl<T: ValueEq> super::recipes::KeyBit for VKey<T> { #[inline] fn key_bit(&self) -> u64 { self.0.value_bit() } }

/// a value used as a key: hashing and equality follow the source language, not Rust's derive
#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct VKey<T: ValueEq>(pub T);
impl<T: ValueEq> VKey<T> {
    /// a value read as a key in place, without a copy (VKey is the value itself: repr(transparent))
    pub fn of(t: &T) -> &VKey<T> { unsafe { &*(t as *const T as *const VKey<T>) } }
}
impl<T: ValueEq> Hash for VKey<T> { fn hash<H: Hasher>(&self, h: &mut H) { h.write_u64(self.0.value_hash()); } }
impl<T: ValueEq> PartialEq for VKey<T> { fn eq(&self, o: &Self) -> bool { self.0.value_eq(&o.0) } }
impl<T: ValueEq> Eq for VKey<T> {}

/// order-independent hash of a keyed collection's entries, order-dependent for a sequence: what a value-semantics
/// library needs so that equal collections hash alike
pub fn hash_entries<'a, T: ValueEq + 'a>(es: impl Iterator<Item = (&'a T, &'a T)>, ordered: bool) -> u64 {
    let mut acc: u64 = if ordered { 0xcbf29ce484222325 } else { 0 };
    for (k, v) in es {
        let h = k.value_hash().rotate_left(17) ^ v.value_hash();
        acc = if ordered { (acc ^ h).wrapping_mul(0x100000001b3) } else { acc.wrapping_add(h) };
    }
    acc
}

/// a hasher for keys that already carry their hash (VKey writes one u64): the target map hashes nothing again
#[derive(Clone, Copy, Default, Debug)]
pub struct PreHashed;
#[derive(Default)]
pub struct PreHasher(u64);
impl Hasher for PreHasher {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bs: &[u8]) { for b in bs { self.0 = (self.0 ^ *b as u64).wrapping_mul(0x100000001b3); } }
    fn write_u64(&mut self, x: u64) { self.0 = x; }
}
impl std::hash::BuildHasher for PreHashed { type Hasher = PreHasher; fn build_hasher(&self) -> PreHasher { PreHasher(0) } }
