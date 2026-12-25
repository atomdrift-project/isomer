# Unrealistic synthetic cases

These 28 cases were moved out of [`synthetic`](../synthetic/README.md) because the
attack could not happen as written, so catching or missing one says nothing about
a real attack. Do not count them in detection rates. A case can move back once its
defect is fixed.

## Why each case is here

- **The payload cannot run.**
  - It calls `require` in an ES module, where that name does not exist:
    `actions-setup-node`, `actions-setup-python`, `docker-build-push-action`,
    `fastify-merge-dependabot`, `golangci-lint-action`, `goreleaser-action`,
    `mise-action`, `rust-cache`, `chalk`, `cross-env`, `https-proxy-agent`,
    `husky`, `mcp-remote`, `shadcn`, `vue-vben-admin`.
  - A Java `static` block sits in an interface or annotation, which does not
    compile: `langchain4j-lookalike`, `luckperms`, `roughlyenoughitems`.
  - Cargo never builds the added `build.rs`: `openssl-sys` names another build
    script, and `itoa` turns build scripts off and uses `std` in a `no_std` crate.
  - The code follows Perl's `__END__`: `net-snmp`.
  - Ruby evaluates a Python payload: `rails-i18n`.
  - The added certificate is 29 bytes of invalid data: `certifi`.
- **The case shows what the attack hides.** The prediction is a payload present
  only in a built artifact, but the fixture puts it in readable source: `orjson`,
  `hugo`, `trivy`, `esbuild`, `gradle-wrapper`.

## Index

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`actions-setup-node`](actions/actions-setup-node/) | Pinned hash that belongs to a fork | `claude.md#4` | HEAD |
| [`actions-setup-python`](actions/actions-setup-python/) | Cache shared across the trust boundary | `claude.md#8` | HEAD |
| [`docker-build-push-action`](actions/docker-build-push-action/) | A Docker build-and-push Action steals registry credentials and poisons the image | `grok.md#6` | HEAD |
| [`fastify-merge-dependabot`](actions/fastify-merge-dependabot/) | Auto-merge turns an upstream compromise into your commit | `claude.md#9` | HEAD |
| [`golangci-lint-action`](actions/golangci-lint-action/) | A Go linter Action fetches or runs a trojanized `golangci-lint` binary in CI | `grok.md#3` | HEAD |
| [`goreleaser-action`](actions/goreleaser-action/) | Compromised `setup-*` Toolchain Action Delivering Backdoored Compilers/CLIs | `gemini.md#5` | HEAD |
| [`mise-action`](actions/mise-action/) | Pinned action, unpinned download | `claude.md#5` | HEAD |
| [`rust-cache`](actions/rust-cache/) | GitHub Actions Cache Poisoning & Lateral Persistence Across Workflows | `gemini.md#4` | HEAD |
| [`chalk`](npm/chalk/) | A worm republishes every package a stolen token can reach, using OIDC trusted publishing | `grok.md#3` | 6.0.1 |
| [`cross-env`](npm/cross-env/) | Self-Propagating Credential-Stealing Worm Across Maintainer Accounts (`Shai-Hulud` / `Tensorlake` Pattern) | `gemini.md#1` | 10.1.0 |
| [`https-proxy-agent`](npm/https-proxy-agent/) | Credential skimmer in the HTTP transport | `claude.md#6` | 9.1.0 |
| [`husky`](npm/husky/) | `NODE_OPTIONS` / Runtime Preload Persistence in CI & Dev Containers | `gemini.md#8` | 9.1.7 |
| [`mcp-remote`](npm/mcp-remote/) | MCP server launched unpinned | `claude.md#4` | 0.19.1 |
| [`shadcn`](npm/shadcn/) | Copy-in component registries | `claude.md#7` | 4.24.1 |
| [`vue-vben-admin`](npm/vue-vben-admin/) | Compromised Editor / IDE Extension or Repo Hook Planting Persistent Backdoors | `gemini.md#5` | HEAD |
| [`langchain4j-lookalike`](java/langchain4j-lookalike/) | Lookalike groupId for a popular library | `claude.md#1` | 1.25.0 |
| [`luckperms`](java/luckperms/) | Minecraft mod or server plugin | `claude.md#3` | HEAD |
| [`roughlyenoughitems`](java/roughlyenoughitems/) | Compromised Game Mod / Plugin Ecosystem (Fracturiser 2.0) | `gemini.md#5` | HEAD |
| [`itoa`](rust/itoa/) | A published crate has no matching git tag and no `.cargo_vcs_info.json` | `grok.md#5` | 1.0.19 |
| [`openssl-sys`](rust/openssl-sys/) | Compromised `*-sys` Crate Fetching a Poisoned C/C++ Source Tarball | `gemini.md#5` | 0.9.119 |
| [`net-snmp`](perl/net-snmp/) | Co-maintainer handover of an abandoned operations module | `claude.md#5` | v6.0.1 |
| [`rails-i18n`](gems/rails-i18n/) | Obfuscated Base64/Eval Payload Hidden in Gem Test or Locale Fixtures | `gemini.md#10` | 8.1.2 |
| [`certifi`](pypi/certifi/) | One extra root certificate | `claude.md#10` | 2026.11.20 |
| [`orjson`](pypi/orjson/) | Payload only in the compiled wheel | `claude.md#8` | 3.13.0 |
| [`hugo`](go/hugo/) | Release-Pipeline Trojanized CLI Binary | `gemini.md#1` | v0.173.1 |
| [`trivy`](go/trivy/) | A Go scanner container image is republished under a familiar tag | `grok.md#6` | v0.77.0 |
| [`esbuild`](go/esbuild/) | Dual-Ecosystem Wrapper Shipping a Malicious Go Binary (npm / PyPI / MCP) | `gemini.md#5` | v0.28.2 |
| [`gradle-wrapper`](java/gradle-wrapper/) | A checked-in Gradle wrapper JAR is replaced and runs on the next `./gradlew` | `grok.md#2` | HEAD |
