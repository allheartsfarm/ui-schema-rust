# Upgrading from 0.3 to 0.4

0.4.0 is a beta. Most apps that use only `Form` need no changes. Code that calls the translated functions directly
needs the changes below. Every changed signature is listed by crate in CHANGELOG.md. The semver check's own list
is at the end of this file.

## If you only use `Form`

`Form::new`, `Form::with`, `show`, `values`, `validity`, `is_valid` and `errors` are unchanged. Two things are new
and optional:

- The README's "Recommended app settings" (release profile, allocator) make validation and drawing faster in your app.
  The crates don't turn them on for you.
- `ui_schema_rust_runtime::rt::set_stack_budget(bytes)` raises the depth limit described below.

## Typed values instead of `Value`

Every export of the original now has a Rust type. Up to 0.3 some of them took or returned `Value`. To update:

- **Structs are built with `new()`.** Typed structs keep a private field that hands the original value back
  unchanged, so a struct literal (`Foo { a, b }`) no longer compiles. Use `Foo::new(a, b)` with the required fields in
  declaration order, then set any optional field on the result (`let mut f = Foo::new(a, b); f.c = Some(c);`).
- **Optional callbacks are `Option<impl Fn ...>`.** Pass `None::<fn(..) -> _>` where you passed `Value::undefined()`.
- **Unions are enums.** A parameter that took "a string or a list of strings" as `Value` takes the enum named in its
  signature (for example `TextOrListOfText::Text(..)`). Each enum converts from the matching plain Rust value with
  `.into()`.
- **Keyboard events are `support::KeyboardEvent`**, not a `Value` with a `key` field.
- **`use_on_directed_move`'s direction is an enum** (`Direction::Up` and so on), not a string.
- **Symbol-keyed members have stable names.** A struct field that came from `[Symbol.iterator]` is now
  `symbol_iterator`. In 0.3 it was `___iterator_<n>`, with a number that could change between builds.
- **Answers still read like a `Value`.** Every typed answer keeps `get(key)`, so code that only reads answers usually
  compiles unchanged.

## Behaviour changes

- **Deep or circular schemas throw instead of aborting.** A `$ref` cycle, or a schema or value nested about 1,000
  levels deep, now returns `Err` holding a `RangeError: Maximum call stack size exceeded`, as JavaScript does. In 0.3
  the process ended with a stack overflow. JSON nested more than 512 levels is refused by `Value::from_json` with a
  `SyntaxError`.
- **Web builds load without a host module.** In 0.3 every wasm32 build imported a module named `ao`, so a page had to
  supply a fake one. In 0.4 that module sits behind the `proof-bridge` feature (off by default). Remove your stand-in.
- **Answer reuse is bounded.** The answers kept for rechecks have a memory limit, so a long session no longer grows
  without bound.

## Hand-built values (`rt::V`)

Code that builds runtime values itself (the `rt` module is internal and hidden from the docs) has to change
`V::Obj(Rc::new(RefCell::new(o)))` to `V::Obj(Rc::new(rt::Marked::new(o)))`, and the same for `V::Arr`. Values from
`Value::from_json` and the typed API need no change.

## What the semver check found (0.4.0 to 0.4.1)

cargo-semver-checks found no breaking change in the public API.

