# Reproduce a Boulder FP16 migration

The campaign starts a fresh Git repository from an allowlist at the pinned FP16-port v0.1.0 commit. It copies the compatibility headers, build definitions, license, tests and verifier. The seed contains no Rust implementation and has no connection to the release repository's Git history. OpenCode gets the pinned upstream C, the ABI declarations and the task contract. It works in an empty directory, returns text and has no file or shell tools. The adapter writes the returned file verbatim after removing an optional Markdown fence and normalizing its trailing newline.

Boulder's scheduler assigns the whole library as one task. Its lifecycle controller runs pure OpenCode using the existing OpenAI subscription. Its round supervisor permits up to three attempts of ten minutes each. The Git merge gate admits a candidate only after verifying the merged tree. A failed gate restores the seed on main and sends diagnostics and the previous candidate to the next generation attempt.

## Run on Linux x86-64 with F16C

Install Bun, Git, GNU build tools, bubblewrap, CMake 3.31, Rust 1.90 with the aarch64-unknown-linux-gnu standard library, and OpenCode with an authenticated OpenAI provider. Use a checkout of Boulder at commit `518397f17cb5ec217bee6542298226d52d8700e0` with Bun dependencies installed. Populate the upstream Git cache first using the release verifier. Each cache directory must contain the commit in `verify/dependencies.json`.

```sh
export RUST_TOOLCHAIN="$(rustc --print sysroot)"
export CMAKE_PREFIX=/path/to/cmake-prefix
export OPENCODE_BIN=/absolute/path/to/opencode
bun campaign/run.ts /path/to/boulder-swarm /path/to/dependency-cache /path/to/new-run
```

The output contains an independent product repository, supervisor state, per-round process receipts, candidate commits, gate logs and a verification report. Inspect the generated Rust with `git -C /path/to/new-run/product show main:src/lib.rs`. The checker runs in a disposable mount and network namespace with a read-only candidate and pinned dependencies. Native execution is tested on the Linux x86-64 host; AArch64 is cross-compiled.
