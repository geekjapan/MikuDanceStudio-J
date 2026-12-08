# vkd3d-shader Rust port for Linux ARM64

This standalone crate builds the vkd3d 2.1 shader compiler as a Rust static
library for little-endian Linux ARM64 with GNU libc. The source tree contains the
24 translated vkd3d units and their Rust ABI support. Cargo builds these sources
directly with Rust 1.95.0.

Run these commands from this directory on Linux ARM64.

```sh
sha256sum --check SOURCE-SHA256SUMS
cargo build --release --locked
```

The archive is `target/release/libvkd3d_shader.a`. Cargo resolves the pinned Rust
dependencies from its usual registry cache. With a populated cache, add
`--offline` to build without network access.

Use `include/vkd3d_shader.h` and `include/vkd3d_types.h` for the public C ABI. The
original `include/vkd3d_shader.map` records the versioned exports for consumers
that link the archive into their own shared library. This crate produces a
static archive.

[Source provenance](SOURCE.md) records the ARM64 translation and runtime
evidence. See [LICENSE](LICENSE), [COPYING](COPYING), and [NOTICES](NOTICES)
for the upstream vkd3d license and notices. The vendored C2Rust bitfield
support retains its [BSD license](vendor/LICENSE-C2Rust).
Vulkan and SPIR-V header licenses are retained in `licenses/`.
