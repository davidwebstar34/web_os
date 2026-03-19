This repo now targets `aarch64` bare metal on the QEMU `virt` machine.

The kernel logic stays in Rust. The only non-Rust build step is assembling `src/boot.s` with `clang`, which is typically available through Xcode Command Line Tools on macOS.

The repo is pinned with `rust-toolchain.toml`, and the wrapper reads that file so it still works even if your shell finds Homebrew `cargo` first.

Install the pinned toolchain once:

```bash
rustup toolchain install nightly
rustup component add rustfmt --toolchain nightly
```

Then use the wrapper:

```bash
./scripts/cargo-nightly.sh build
./scripts/cargo-nightly.sh run
```

`run` boots the kernel under `qemu-system-aarch64`, prints to the PL011 UART, and requests a PSCI shutdown.

Work based on: [Writing an OS in Rust” by Philipp Oppermann](https://os.phil-opp.com/)
