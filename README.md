# Atomdrift Isomer

**NOTE: This PoC is now integrated into https://github.com/atomdrift-project/scan - look for the `drift` subcommand.**

Atomdrift Isomer was an experiment in detecting software supply-chain attacks by comparing two versions of the same software.

Why does a patch release of your favorite JavaScript library suddenly need to download and run a shell script at install time?

We use [Atomdrift Scan](https://github.com/atomdrift-project/scan) to figure out what each version can do. Even when both versions look benign on their own, the difference can be suspicious.

## What we look for

- New npm install hooks, especially ones that fetch code or run a newly added script.
- A small change that adds a surprising number of capabilities. We expect fewer new capabilities in a patch release than in a major release.
- Small changes buried in large files. We scan the changed lines separately so a few lines of malicious JavaScript stand out in a multi-megabyte bundle.
- Changes to ELF, PE and Mach-O binaries that leave the original code intact but redirect the entry point to newly added code. We also flag new memory mappings that are both writable and executable.
- Programs whose code grows by a quarter or more, and that gain a new kind of capability, while claiming to be the same version.
- Dependencies the registry has taken down for malware, or package names missing from the registry that someone else might claim.

## Usage

With [Rust](https://rust-lang.org/) installed, run `make install`. Like `diff`, Isomer takes the old version first.

```bash
isomer fs ./old ./new --offline
isomer purl pkg:npm/left-pad@1.2.0 pkg:npm/left-pad@1.3.0
isomer oci nginx:1.25 nginx:1.26
isomer ci --format sarif
```

Isomer checks live registry metadata by default, even for local comparisons. Use `--deps` to download and scan added or changed runtime dependencies, or `--offline` to disable network access.

By default, Isomer exits with `1` for new High or Critical findings, `2` for an analysis error and `0` otherwise. Adjust the threshold with `--fail-on`.

Atomdrift Isomer is available under the [Apache License 2.0](LICENSE).
