# Changelog

All notable changes to isomer. Versions follow [semantic versioning](https://semver.org/spec/v2.0.0.html).

## 0.7.0 (2026-12-22)

### Security

- Your `ISOMER_LLM_KEY` was sent to every endpoint in a failover chain; now only the first provider sees it.
- An LLM endpoint could redirect your prompts to another host; such redirects are now refused.
- A tiny hostile SquashFS image could exhaust memory through `ruzstd` (RUSTSEC-2026-0344); the new decoder enforces limits.
- A crafted NSIS installer could overflow the stack; string expansion no longer recurses.
- Packages naming a private repository are no longer answered with their public namesake's bytes.
- Go module zips with duplicate file names no longer verify, since the hash never saw the smuggled file.
- Container layers that Docker would read differently are refused, so files cannot hide from inspection.

### Features

- `--llm` now accepts claude, gemini, openai and openrouter by name, with optional model and effort.
- Each LLM provider reads its own key from `~/.tok`, so failover chains can mix vendors.
- Package install hooks that reach a suspicious script, even through imports, are now flagged.
- GitHub Actions steps that run a suspicious script with secrets in the environment are now flagged.
- Perl gets real data-flow tracing, following `%ENV` reads through interpolation, file handles and loops.
- Commands in crontabs, systemd units and desktop entries are now analyzed as scripts.
- Encoded blobs hidden in SVG and JSON files are now exposed to detection rules.
- ELF and Mach-O binaries, shell scripts and persistence configs hidden under single-byte XOR are now carved out and analyzed.

### Fixes

- Typosquatted npm dependencies went unreported because those rules never matched; they match now.
- Typo checks now know about 1,000 popular npm and PyPI packages each, not under 100.
- PHP and batch files can no longer hide behind a forged signature or leading binary junk.
- Pickle payloads hidden behind octal escapes, surplus arguments or piles of decoys are now found.
- CI scripts in arbitrarily named GitLab, Azure, CircleCI and Buildkite jobs are no longer missed.
- Nuitka 4 programs are now unpacked, and bundles that fail to unpack are reported as partly analyzed.
- Pinned NuGet versions report their own vulnerabilities and deprecation, not those of the latest release.
- Misspelled `--llm` provider names are now an error, not mistaken for a URL.

### Optimizations

- Large pattern indexes are now compact NFAs, not DFAs that held gigabytes of memory.
- The `tract` ONNX runtime is gone, replaced by a small native evaluator and dozens fewer dependencies to trust.
- Calls in minified bundles are looked up by name, instead of walking every call for every rule.

## 0.6.0 (2026-12-15)

### Features

- Catch binary grafts in ELF, PE, and Mach-O: entry hijacks, W+X mappings, new callbacks, and retained build IDs.
- Flag new npm install hooks, native binaries, and top-level scripts that a package release never shipped.
- Catch execution injected on changed lines and score diffs alone so bloated bundles cannot hide implants.
- Gate on total added behavioral mass via `verdict.behavior_mass` so piles of ordinary capabilities still trip alarms.
- Check live registry metadata by default, treating takedowns and npm tombstones as malware unless `--no-follow` disables it.
- Profile changed and replaced dependencies under `--deps`, escalating new capability classes or higher risk to High.
- Select rule feeds with `--feed` and authenticate via login or CI token; no silent fallback on denied plans.
- Accept comma-separated LLM endpoints for automatic failover, dropping the old `--llm-timeout` flag.
- Name changed MITRE ATT&CK and MBC techniques offline instead of dumping raw opaque IDs.
- Expose isomer as a Rust library behind an optional CLI feature, and raise MSRV to Rust 1.97.

### Fixes

- Breaking: drop the LLM key flag and require `ISOMER_LLM_KEY` so secrets never leak into process listings.
- Stop fetched artifacts with identical basenames from overwriting each other and silently reporting clean.
- Scope `isomer ci` git diffs to the target subdirectory instead of scanning the entire enclosing repository.
- Refuse truncated git listings and read raw blobs with `git cat-file` without deadlocking on huge files.
- Stop raw model probability alone from turning a benign ML classification into a false alarm.
- Feed the LLM only relevant changed lines so noisy benign matches stop burying real attacks.
- Stop treating a new call site for an existing capability as newly introduced execution.
- Report failed registry lookups as unknown, never as a missing or clean package.
- Pair Composer Git exports with mismatched wrapper directories when both manifests declare the same package.

### Optimizations

- Decode each archive once per comparison instead of re-decompressing per member; xz 5.6.0 no longer burns fifteen minutes.

## 0.5.0 (2026-08-14)

- Normalize Git snapshots and Python sdist/wheel layouts before diffing.
- Extract changed source from archives and show its line-level delta.
- Preserve composite findings and rank evidence across the complete change.
- Recognize prerelease transitions and apply a tight behavioral budget.
- Detect public APIs backed by floating young dependencies.
- Detect auto-loaded source or scripts that download, write, and execute payloads.
- Improve npm entrypoint discovery and local LLM guidance.
- Detect 132/132 corpus attacks with no false positives across 98 clean transitions.

## 0.4.1 (2026-08-14)

### Version comparison

- Four-part versions are now parsed and compared in full.
- `Bump::classify` rewritten as a component-wise walk to the deeper of the two versions: the first differing component decides.

### Build & CI

- `cargo test --locked --lib` → `cargo test --locked` across native, FreeBSD, and OpenBSD jobs; isomer is a binary crate.
- Release matrix split into fast (native, Windows, cross — ~30 min) and slow (emulated/VM platforms — up to 75 min) waves.
- New `.cargo/config.toml`: `-lstdc++` for illumos (`unrar_sys` via cleave compiles C++ and rustc links `-nodefaultlibs`), `-lgcc` for 32-bit ARM musl (jemalloc's `__ffsdi2` / byte-width CAS intrinsics).

### Dependencies

- cleave 2.7.1 → 2.7.2, atomdrift-scan 2.7.0 → 2.7.1, plus filefacts, fletch, stng 1.8.0 → 1.9.0, libredox 0.1.19 → 0.1.20.

## 0.4.0 (2026-08-14)

### Three new detectors, none rule-dependent

- Same-version binary repacks where the metrics move but the version doesn't.
- Encoded single-line payloads newly wired into a package entrypoint.
- Readable implants grafted in, caught by timestamp outliers rather than obfuscation.

### Sharper judgment

- Reads versions from artifact metadata; without one, every release-pressure check was silently off.
- `--deps` findings now change the verdict instead of just printing.
- Dependency ranges resolve to current, not their floor — pinning to the floor is how you miss event-stream.

### Fixes

- `isomer ci --deps` silently skipped both dependency folding and LLM interpretation.
- `--offline` didn't actually suppress the LLM.
- An unreadable base file could fabricate the signal that lowers a verdict.
- CI hardening: a caller-supplied `--base` could forge GitHub workflow outputs.
- Rules now auto-update like scan does.

### Output

- Versioned features block in JSON for ML consumers.
- Trait grid ranked by criticality × confidence, capped at 24.
- Terminal row caps no longer truncate the data the verdict is computed from.

## 0.3.0 (2026-08-14)

### Detection

- Shape signals: a dense capability jump in few files, or a package that deletes its own tree, now escalates alone.
- A patch or same-version repack that gains behavior is raised to High. Disproportion is the signal.
- Source archives read whole — build macros, fixtures, payload carriers stay in the diff.
- Two new shapes named: a build macro growing a joined shell eval, and an unchanged loader over a changed compressed carrier. The xz shape.
- Archive roots normalized, so `pkg-1.2.3/` and `pkg-1.2.4/` pair as one member.
- Cleanups score as cleanups: disabled handlers, removed traits, falling risk read Notable, not hostile.

### False positives, gone

- absent → present identity is not drift. Only stripped identity is.
- Filename-only identity never compared against manifest identity.
- Empty identity objects likewise.
- Absolute ML risk no longer condemns. Only a worsening band moves the verdict.

### The model

- Its verdict now raises displayed severity, and the risk bar with it. It never lowers.
- The gate stays deterministic. A hallucination must not fail your build.
- Raised numbers are labeled `azoth+llm`.
- Prompt rewritten around an evidence order, and taught what remediation looks like.
- `--format interpret` prints the exact payload and never calls out.

### Output

- `--explain` removed. One view. If isomer speaks, it shows everything.
- Gained capabilities render as a tree: `+` new class, `↑` grown.
- Removed high-risk behavior gets its own section.
- Hunks name the member, dim the path, wrap instead of truncate.

### Distribution

- 20 targets: Linux gnu/musl (x86_64 → riscv64, s390x, ppc64le, loongarch64, arm), macOS, Windows, the BSDs, illumos, Solaris, Haiku, Hurd.
- macOS binaries signed and notarized; a preflight proves the credentials before any build.
- Sigstore provenance attestation, checksums, per-target retry, dry runs.
- Runtime smoke tests on OpenIndiana, Tribblix, GhostBSD, openEuler, BlissOS.

### Build

- New `release-lto` profile — fat LTO, one codegen unit — for shipped binaries. Everyday `cargo build --release` gets thin LTO.
- cleave and atomdrift-scan rev pins dropped; `Cargo.lock` holds the commit.

## 0.2.0 (2026-08-11)

### Added

- Rename-aware artifact pairing.
- git rename detection in `ci`.
- Scope reporting (source only / source + build output) so a run whose base build failed can't read as a clean full comparison.
- `make validate-samples`.

### Removed

- `.isomer.toml` suppression policy; unnecessary for differential analysis.

### Changed

- Clean CI runs emit a one-line step summary instead of a full report.

## 0.1.0 (2026-08-11)

First release!
