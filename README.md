# Morse ornament
ChatGPT and Bart Massey

BBC micro:bit V2, Embassy, microbit-bsp 0.4.0.

```
rustup target add thumbv7em-none-eabihf
cargo build --release
cargo run --release
```

Running requires probe-rs. This is an uncompiled classroom reference; verify the BSP Frame API and dependency features when building. The space after SNOW leaves the spare pixel dark.

## License

This work is made available under the "MIT License". See the
file `LICENSE.txt` in this distribution for license terms.
