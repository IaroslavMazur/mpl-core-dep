This repo showcases an issue with the [`0.11.1-beta.1`](https://crates.io/crates/mpl-core/0.11.1-beta.1) version of the `mpl-core`crate.

It contains an empty Anchor project (created via `anchor init`) with the `mpl-core` crate added as a dependency.

Try running `anchor build` in this repo - and notice how it fails with the following errors:
```bash
Compiling mpl-core v0.11.1-beta.1
error[E0308]: const not compatible with trait
  --> src/hooked/mod.rs:99:9
   |
99 |         const DISCRIMINATOR: &[u8] = &[0u8; 8];
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^ lifetime mismatch
   |
   = note: expected reference `&'static _`
              found reference `&_`
note: the anonymous lifetime as defined here...
  --> src/hooked/mod.rs:99:30
   |
99 |         const DISCRIMINATOR: &[u8] = &[0u8; 8];
   |                              ^
   = note: ...does not necessarily outlive the static lifetime

error[E0308]: const not compatible with trait
   --> src/hooked/mod.rs:121:9
    |
121 |         const DISCRIMINATOR: &[u8] = &[0u8; 8];
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^ lifetime mismatch
    |
    = note: expected reference `&'static _`
               found reference `&_`
note: the anonymous lifetime as defined here...
   --> src/hooked/mod.rs:121:30
    |
121 |         const DISCRIMINATOR: &[u8] = &[0u8; 8];
    |                              ^
    = note: ...does not necessarily outlive the static lifetime

For more information about this error, try `rustc --explain E0308`.
error: could not compile `mpl-core` (lib) due to 2 previous errors
```
