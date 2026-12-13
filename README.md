# fp16-port

A Rust port of the complete host conversion API of [Maratyszcza/FP16 at 782eea1](https://github.com/Maratyszcza/FP16/tree/782eea126dc5c755827be751a099eb01826175cf). It provides all ten functions and four installed header paths under the upstream MIT license. The conversion implementation lives in Rust.

## Use from Rust

Add the tagged repository to your Cargo dependencies.

```toml
[dependencies]
fp16-port = { git = "https://github.com/ForeverMJ/fp16-port", tag = "v0.1.0" }
```

```rust
use fp16_port::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};

assert_eq!(fp16_ieee_from_fp32_value(1.5), 0x3e00);
assert_eq!(fp16_ieee_to_fp32_value(0x3e00), 1.5);
```

The Rust API uses native IEEE value conversion on AArch64, with the F16C target feature, or when requesting the Cargo feature `native`. The generic x86-64 build defaults to the portable profile.

## Use from C or C++

Put the source under `vendor/fp16-port`, keep the existing FP16 includes and calls, and rebuild the consumer. Upstream inlines its implementation into each caller. The replacement needs a linked Rust archive. CMake builds and links it using Cargo.

```cmake
add_subdirectory(vendor/fp16-port)
target_link_libraries(my_application PRIVATE fp16)
```

The Linux release archive includes headers and a static library. For a manual build use `cc app.c -Iinclude lib/libfp16_port.a -lm -ldl -pthread -o app`. C headers select the native or portable path per translation unit using the upstream configuration macros.

## What the release checks

| Public API group | Methods and coverage |
| --- | --- |
| IEEE and ARM alternative half → float or float bits (4 functions) | Compared returned bits for every one of 65,536 inputs in each of three build profiles. |
| Float → IEEE or ARM alternative half (2 functions) | Compared every one of 4,294,967,296 input bit patterns for each format in the portable profile. Repeated the full IEEE check with GCC native half and F16C intrinsic profiles. |
| 32- and 64-bit reinterpretation in both directions (4 functions) | Checked that each x86-64 release symbol and its C reference implement the same register bit-copy and return. This covers all register values, including NaN payloads. |
| Upstream compatibility | All 66 tests from the original seven GoogleTest sources passed unchanged. |
| Real downstream | Built the complete pinned NNPACK scalar library with each dependency. Through its public half-weight fully connected inference API, all 828 float outputs from 64 calls matched byte for byte. |

The exhaustive comparison establishes returned-bit equivalence on the tested Linux x86-64 build with round-to-nearest-even. For the two signed-zero inputs to the upstream to-bits functions, the oracle uses the specified signed-zero result because the C implementation can call `__builtin_clz(0)`. Native paths also pass seven rounding probes in each of four modes. Floating-point exception flags, full non-default rounding domains, GPU device toolchains and other host ABIs remain outside this evidence. AArch64 has been cross-compiled only. [Protocol](verify/protocol.md) · [Machine-readable results](evidence/linux-x86_64.json)

On an i7-14700KF, a scalar NNPACK layer with 257 inputs and 16 outputs took a median of 2.65 µs per call with upstream FP16 and 8.72 µs with this release (3.28× elapsed time). Five interleaved samples per build ran 30,000 calls each and returned the same checksum. [Benchmark source](verify/benchmark.c) · [Samples](evidence/benchmark.json)

## Reproduce

Use a Linux x86-64 machine with F16C, Git, tar, Python 3, GCC/G++, GNU binutils, CMake 3.31 and Rust/Cargo 1.90. The verifier fetches pinned upstream, downstream and test dependencies on first use.

```sh
cargo test --locked
cargo test --locked --features native
python3 verify/verify.py --report results.json
```

To compare performance, build target `fc_benchmark` in each NNPACK consumer build configured by `verify/nnpack.py` and run the two binaries in alternating order. Each prints nanoseconds per inference and its checksum.

The six isolated OpenCode attempts returned no candidate before their timeouts. Codex implemented the release and ran the independent checks. [Generation record](evidence/generation.json)

## Boulder-generated implementation

A subsequent run began with an empty Rust source tree, using the fixed v0.1.0 integration and verifier. Boulder dispatched pure OpenCode, verified its first complete candidate and merged it. The seed-to-merge diff contains only the generated Rust file. A negative control changing one bit failed verification and the gate restored the original commit. [Generated implementation](https://github.com/ForeverMJ/fp16-port/blob/c44e1c6e788bcc4895e6cc840c36691da7113703/src/lib.rs) · [Run evidence](evidence/boulder-fp16) · [Reproduce](campaign/README.md)
