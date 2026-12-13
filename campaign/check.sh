#!/bin/bash
set -eu
# Mount only build tools, pinned inputs and the candidate. Each invocation is disposable.
repo=$1 cache=$2 report_dir=$3
receipt=$(mktemp -d "$report_dir/receipt.XXXXXX")
args=(--unshare-all --die-with-parent --new-session --clearenv
  --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib
  --symlink usr/lib64 /lib64 --dev /dev --proc /proc --tmpfs /tmp
  --dir /etc --ro-bind /etc/alternatives /etc/alternatives --ro-bind /etc/ld.so.cache /etc/ld.so.cache
  --ro-bind "$repo" /candidate --ro-bind "$RUST_TOOLCHAIN" /rust
  --ro-bind "$CMAKE_PREFIX" /cmake --bind "$receipt" /out
  --setenv PATH /cmake/bin:/rust/bin:/usr/bin --setenv HOME /tmp
  --setenv CARGO_HOME /tmp/cargo --setenv CARGO_TARGET_DIR /tmp/target
  --setenv PYTHONDONTWRITEBYTECODE 1 --chdir /candidate)
for dep in fp16 cpuinfo googletest fxdiv nnpack psimd pthreadpool; do
  args+=(--ro-bind "$(realpath "$cache/$dep")" "/cache/$dep")
done
bwrap "${args[@]}" /bin/bash -ec '
  rustc --edition=2021 -O --crate-type=rlib --target aarch64-unknown-linux-gnu src/lib.rs -o /tmp/aarch64.rlib
  cargo test --locked
  cargo test --locked --features native
  python3 verify/verify.py --cache /cache --report /out/report.json
'
mv "$receipt/report.json" "$report_dir/report.json"
rmdir "$receipt"
