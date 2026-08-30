# Rust Patterns

Five classic design patterns as small, runnable Rust demos — one file per
pattern, each narrating what it does when you `cargo run`. The twist: every
demo also shows what the compiler *prevents*, as commented-out lines annotated
with the exact error they trigger (each one verified against real `rustc`
output).

- **Builder** — a burger assembled step by step; `build()` consumes the
  builder and yields a final product, drawn as ASCII art.
- **Factory** — an enum picks the concrete type; callers only ever see
  `Box<dyn Toy>`.
- **Newtype** — unit-safe arithmetic: `Metres / Seconds = MetresPerSecond`,
  and adding metres to seconds doesn't compile.
- **RAII** — a mutex guard that unlocks by being dropped; there is no
  `unlock()` to forget.
- **Typestate** — a file whose open/closed state lives in the type, so
  reading a closed file is a compile error, not a runtime one.

A taste, from the typestate demo:

```rust
let file = File::new("demo.txt"); // File<Closed>
let file = file.open();           // File<Open>
file.read();                      // Reading from file_descriptor 3.
let file = file.close();          // File<Closed> again
// file.read();                   // error: no method `read` on `File<Closed>`
```

## Running

Requires Rust 1.85+ (the crate uses edition 2024); install via
[rustup](https://rustup.rs) if needed. Then:

```console
$ cargo run

--- Builder ---
Burger built: [TopBun, Lettuce, Cheese, Tomato, Patty, BottomBun]
  .-~~~~~~~-.
 / o   o   o \
|\/\/\/\/\/\/\|
|=============|
(-------------)
|#############|
 \___________/
...
```

No dependencies — just the standard library. Each pattern lives in
`src/patterns/` and is wired into a titled demo loop in `src/main.rs`; to
explore one, read its file and uncomment the "doesn't compile" lines to watch
the compiler enforce the pattern.
