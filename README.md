# KiCad Rust API

Allows you to develop add-ons and tools that interact with a running instance
of [KiCad](https://kicad.org).  This library is built against the official 
KiCad IPC API.

```rust
use kicad::{connection};

fn main() {
    let c = kicad::connection::new()
        .connect()
        .expect("KiCad not running!");

    // todo
}
```

## Building

Run `git submodule update --init` to check out KiCad, where the API definitions
are sourced from.

`cargo build` should be enough after that.

