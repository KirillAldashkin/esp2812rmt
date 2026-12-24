[![Crates.io Version](https://img.shields.io/crates/v/esp2812rmt)
](https://crates.io/crates/esp2812rmt)

# `esp2812rmt`
**Low level driver for WS2812 LEDs using RMT peripheral via [`esp-hal`](https://github.com/esp-rs/esp-hal).**

## Usage
[Create a Rust project targeting Espressif](https://docs.espressif.com/projects/rust/book/). Then install this package as usual:
```bash
cargo add esp2812rmt
```

## Examples
There are some examples in [the corresponding folder](examples). First you need to configure them for your chip:
1. Set your target in `[build]` block of [`config.toml`](.cargo/config.toml)
2. Set your chip in feature flags of `[dev-dependencies]` in [`Cargo.toml`](Cargo.toml)

Then you can run any example with:
```bash
cargo run --release --example $EXAMPLE
```

## License
Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
