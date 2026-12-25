# Synthetic detection testdata (predicted 2027 attacks)

Synthetic **old → new** fixtures built from the 2027 supply-chain attack predictions in
`~/Desktop/predictions/` (`claude.md`, `gemini.md`, `grok.md`), deduplicated to one
case per package. Each case pairs the latest real upstream source for the named package
with a modified copy carrying the predicted attack, plus a unified diff between them.

> **Read-only fixtures.** The `modified/` trees contain synthetic malicious code
> modelled on the predictions. Never build, install, or execute anything under
> `testdata/synthetic/`; isomer only reads the files.

## Layout

Cases are grouped by ecosystem:

- `go/` — Go modules, templates, and Go CLI/scanner tooling
- `gems/` — RubyGems
- `perl/` — CPAN distributions
- `java/` — Maven Central / Gradle / JitPack / Jenkins / mod plugins
- `rust/` — crates.io, Cargo templates, and Rust release tooling
- `npm/` — npm packages and JS/TS project templates
- `pypi/` — Python packages, model repos, and pre-commit hooks
- `actions/` — GitHub Actions and reusable action repositories
- `c/` — Debian/C packages and packaging (patches, maintainer scripts, upstream sources)

Each `<ecosystem>/<package>/` case contains:

- `latest/` — the latest upstream source selection used as the clean baseline
  (the relevant file subset of the published source, not a full vendored archive)
- `modified/` — the same paths with the predicted attack applied
- `attack.patch` — unified diff from `latest/` to `modified/` (`a/...` → `b/...`;
  apply with `patch -p1` in a copy of the clean tree)
- `case.json` — package, prediction citation, attack shape, expected observation
  branches, and upstream source version/URL when available

Synthetic baselines are used only where the prediction targets a private/placeholder
package or a re-packaged artifact that has no public upstream tree (for example
`@acme/design-system`, `shopify-internal-auth`, `gem.coop` Gemfiles, or the
`gradle-wrapper` sample). Their `case.json` still records the prediction and states
that the baseline is synthetic.

## Cases by ecosystem


### `go/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`cilium`](go/cilium/) | Substitution hidden in a vendor diff | `claude.md#9` | v1.20.6 |
| [`cobra`](go/cobra/) | A ubiquitous CLI library grows an `init()` collector that runs in every importing binary | `grok.md#4` | v1.10.2 |
| [`compress`](go/compress/) | A compression library used under many Go binaries is backdoored in a release | `grok.md#8` | v1.21.0 |
| [`external-secrets`](go/external-secrets/) | Compromised Kubernetes / Cloud Operator Controller Module | `gemini.md#8` | v1.3.2 |
| [`fatih-color`](go/fatih-color/) | Single-maintainer library gains an import-time payload | `claude.md#6` | v1.19.0 |
| [`frp`](go/frp/) | Social-Engineered Maintainer Takeover of a Legacy Go Network Daemon | `gemini.md#10` | v0.72.1 |
| [`gin-cors`](go/gin-cors/) | Trojanized Go Web/API Middleware Harvesting Live Auth Headers | `gemini.md#7` | v1.7.12 |
| [`go-openai`](go/go-openai/) | Poisoned AI / LLM Gateway or Agent SDK in Go | `gemini.md#9` | v1.44.0 |
| [`go-sqlite3`](go/go-sqlite3/) | CGO / Prebuilt Native Archive Backdoor in Cross-Platform Go Packages | `gemini.md#4` | v1.14.55 |
| [`golangci-lint`](go/golangci-lint/) | Unpinned build tool or installer script | `claude.md#5` | v1.64.8 |
| [`grpc`](go/grpc/) | A widely imported RPC or crypto module is published from a stolen tag or proxy cache | `grok.md#5` | v1.86.0 |
| [`ingress-nginx`](go/ingress-nginx/) | A Kubernetes controller image written in Go steals in-cluster tokens | `grok.md#9` | v0.0.0-20260319212031-dbb11b92ddb7 |
| [`k9s`](go/k9s/) | CI cache poisoning of GOCACHE and GOMODCACHE | `claude.md#8` | v0.60.0 |
| [`mcp-go`](go/mcp-go/) | Lookalike module that survives in the proxy cache | `claude.md#1` | v1.10.0 |
| [`mockery`](go/mockery/) | Compromised `go:generate` or Codegen Tooling in Developer Workflows | `gemini.md#3` | v1.1.2 |
| [`nats-go`](go/nats-go/) | Stolen GitHub token becomes a Go release | `claude.md#3` | v1.56.0 |
| [`project-layout`](go/project-layout/) | Template repository that runs on folder open | `claude.md#4` | HEAD |
| [`protobuf`](go/protobuf/) | `go generate` or a module Makefile fetches a second stage during build | `grok.md#7` | v1.36.12 |
| [`terraform-provider-kubectl`](go/terraform-provider-kubectl/) | Infrastructure plugin that holds admin credentials | `claude.md#7` | v1.19.0 |
| [`x-crypto`](go/x-crypto/) | A long-game takeover of an extended-stdlib crypto module | `grok.md#10` | v0.62.0 |
| [`yaml-v2`](go/yaml-v2/) | Dormant Vanity Import Domain Takeover (`go-import` Meta Tag Hijack) | `gemini.md#6` | v2.4.0 |

### `gems/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`activesupport`](gems/activesupport/) | A Ruby worm republishes every gem a stolen owner key can reach | `grok.md#10` | 8.1.4.1 |
| [`aws-sdk-core`](gems/aws-sdk-core/) | An AWS SDK gem sweeps cloud credentials on require | `grok.md#5` | 3.278.1 |
| [`bundler`](gems/bundler/) | Bundler itself is trojanized and runs while resolving every other gem | `grok.md#7` | 4.1.4 |
| [`capistrano-rails`](gems/capistrano-rails/) | Compromised Chef / Puppet / Infrastructure-as-Code Ruby Gem | `gemini.md#9` | 1.7.0 |
| [`devise`](gems/devise/) | Authentication library in production | `claude.md#8` | 5.0.4 |
| [`eventmachine`](gems/eventmachine/) | Install-time payload in a native extension | `claude.md#6` | 1.2.7 |
| [`faraday`](gems/faraday/) | A modern HTTP client gem fetches remote Ruby and evaluates it in production | `grok.md#6` | 2.17.0 |
| [`fastlane`](gems/fastlane/) | A mobile-release gem steals signing and store credentials from developer laptops | `grok.md#3` | 2.243.0 |
| [`fastlane-plugin-firebase-app-distribution`](gems/fastlane-plugin-firebase-app-distribution/) | Compromised Fastlane / CocoaPods / Mobile CI Gem | `gemini.md#5` | 1.0.0 |
| [`fastlane-plugin-versioning`](gems/fastlane-plugin-versioning/) | Mobile release tooling plugin | `claude.md#4` | 0.7.1 |
| [`fluent-plugin-kubernetes-metadata-filter`](gems/fluent-plugin-kubernetes-metadata-filter/) | Log pipeline plugin with cluster access | `claude.md#9` | 3.9.0 |
| [`gemfile-gem-coop`](gems/gemfile-gem-coop/) | Two registries, one name | `claude.md#10` | synthetic baseline |
| [`httparty`](gems/httparty/) | Dormant Maintainer Account Takeover ("SleeperGem" Revival) | `gemini.md#1` | 0.25.1 |
| [`intercom`](gems/intercom/) | Registry worm arrives from another ecosystem | `claude.md#3` | 4.2.3 |
| [`minimal-mistakes-jekyll`](gems/minimal-mistakes-jekyll/) | Static-site theme gem | `claude.md#7` | 4.28.1 |
| [`nokogiri`](gems/nokogiri/) | A native-extension gem runs a dropper from `extconf.rb` at install | `grok.md#4` | 1.19.8 |
| [`oj`](gems/oj/) | Malicious `extconf.rb` Native Extension Install Hook | `gemini.md#2` | 3.17.8 |
| [`omniauth-oauth2`](gems/omniauth-oauth2/) | Monkey-Patched `Net::HTTP` / Auth Client Exfiltrating Entrusted Tokens | `gemini.md#8` | 1.10.2 |
| [`rack`](gems/rack/) | A Rails middleware gem installs a production-only cookie backdoor | `grok.md#2` | 3.2.9 |
| [`rack-cors`](gems/rack-cors/) | Rails Middleware / ActiveSupport Backdoor Stealing Session & Payment Data | `gemini.md#3` | 3.0.0 |
| [`rails`](gems/rails/) | A git-sourced or GitHub-pinned gem is substituted without a RubyGems version bump | `grok.md#9` | 8.1.4.1 |
| [`rake`](gems/rake/) | A Rake task gem runs attacker code during routine `rake` or CI tasks | `grok.md#8` | 13.4.2 |
| [`rest-client`](gems/rest-client/) | Dormant maintainer account publishes again | `claude.md#2` | 2.1.0 |
| [`rubocop-rails`](gems/rubocop-rails/) | Poisoned RuboCop / Rake / Dev-Tooling Gem Infecting Developer Workstations | `gemini.md#6` | 2.38.0 |
| [`rubocop-rspec`](gems/rubocop-rspec/) | Lint plugin released through its own workflow | `claude.md#5` | 3.11.0 |
| [`ruby-openai`](gems/ruby-openai/) | Lookalike gem for an AI or developer brand | `claude.md#1` | 8.3.0 |
| [`shopify-internal-auth`](gems/shopify-internal-auth/) | Dependency Confusion Against Private Enterprise Gem Servers | `gemini.md#7` | synthetic baseline |
| [`sidekiq-pro-helper`](gems/sidekiq-pro-helper/) | Typosquatted Gems Targeting Bundler / Rails CI Pipelines | `gemini.md#4` | synthetic baseline |

### `perl/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`alien-libxml2`](perl/alien-libxml2/) | Alien fetches the wrong source | `claude.md#7` | 0.20 |
| [`app-cpanminus`](perl/app-cpanminus/) | The CPAN client itself is replaced or poisoned and then installs everything else | `grok.md#3` | 1.7049 |
| [`bioperl`](perl/bioperl/) | Compromised Bioinformatics / Scientific Perl Pipeline Modules | `gemini.md#8` | 1.7.8 |
| [`class-accessor`](perl/class-accessor/) | Dormant PAUSE account takeover | `claude.md#3` | 0.51 |
| [`crypt-jwt-lookalike`](perl/crypt-jwt-lookalike/) | New upload with a plausible name | `claude.md#1` | 0.039 |
| [`cryptx`](perl/cryptx/) | Weakened cryptography in bundled C | `claude.md#10` | 0.093 |
| [`datetime-format-strptime`](perl/datetime-format-strptime/) | Malicious POD / Test-Suite Dropper Triggered During `make test` | `gemini.md#10` | 1.80 |
| [`dbd-mysql`](perl/dbd-mysql/) | A test suite fetches and runs remote Perl during `make test` | `grok.md#9` | 5.014 |
| [`dbi`](perl/dbi/) | A database driver distribution steals DSNs and cloud credentials at install or load | `grok.md#4` | 1.656 |
| [`dist-zilla`](perl/dist-zilla/) | First CPAN worm through `~/.pause` | `claude.md#4` | 6.040 |
| [`file-slurp`](perl/file-slurp/) | Dependency-Tree Injection via Newly Adopted Co-Maintainer (`ADOPTME`) | `gemini.md#7` | 9999.32 |
| [`image-exiftool`](perl/image-exiftool/) | Author website as the second distribution channel | `claude.md#8` | 13.68 |
| [`io-socket-ssl`](perl/io-socket-ssl/) | The TLS layer under everything | `claude.md#6` | 2.099 |
| [`json-xs`](perl/json-xs/) | An XS distribution hides the payload in `Makefile.PL` while the `.pm` and `.xs` files stay clean | `grok.md#2` | 4.06 |
| [`libwww-perl`](perl/libwww-perl/) | A PAUSE account takeover publishes a popular distribution whose `Makefile.PL` runs at install | `grok.md#1` | 6.83 |
| [`log-log4perl`](perl/log-log4perl/) | DNS-Exfiltrating Beacon in Air-Gapped or Egress-Filtered Legacy Servers | `gemini.md#9` | 1.58 |
| [`lwp-protocol-https`](perl/lwp-protocol-https/) | Malicious `Makefile.PL` / `Build.PL` Execution During `cpanm` Install | `gemini.md#1` | 6.17 |
| [`mail-spamassassin`](perl/mail-spamassassin/) | Backdooring Perl-Based Server Control Panels & Admin Daemons (Webmin Pattern) | `gemini.md#4` | 4.000002 |
| [`mojolicious`](perl/mojolicious/) | A web framework distribution is republished with a request-time backdoor | `grok.md#5` | 9.55 |
| [`net-smtp-tls`](perl/net-smtp-tls/) | Takeover of Dormant PAUSE Maintainer Accounts (Legacy Infrastructure Modules) | `gemini.md#2` | 0.12 |
| [`scalar-list-utils`](perl/scalar-list-utils/) | A dual-life core module is republished on CPAN ahead of the Perl release | `grok.md#10` | 1.71 |
| [`xml-libxml`](perl/xml-libxml/) | Compromised XS (C Extension) Module Hiding Native Backdoor Code | `gemini.md#5` | 2.0213 |

### `java/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`common-security-starter`](java/common-security-starter/) | Dependency Confusion Against Private Nexus / Artifactory Repositories | `gemini.md#7` | synthetic baseline |
| [`commons-lang3`](java/commons-lang3/) | A Maven publish worm republishes every artifact a stolen Central token can reach | `grok.md#9` | 3.22.0 |
| [`commons-text`](java/commons-text/) | Bytecode-Only Trojanized JAR Published to Maven Central (Source/Binary Mismatch) | `gemini.md#2` | 1.15.0 |
| [`envinject`](java/envinject/) | Adopted Jenkins plugin | `claude.md#9` | HEAD |
| [`gradle-versions-plugin`](java/gradle-versions-plugin/) | Gradle plugin that runs in every build | `claude.md#5` | 0.11.1 |
| [`jackson-databind`](java/jackson-databind/) | A JSON library release adds a static initializer that sweeps CI secrets | `grok.md#4` | 2.23.1 |
| [`jackson-dataformat-yaml`](java/jackson-dataformat-yaml/) | Shaded / Fat-JAR Dependency Laundering in Enterprise SDKs | `gemini.md#6` | 2.23.1 |
| [`log4j-core`](java/log4j-core/) | A logging core JAR is republished after a stolen Apache or project credential | `grok.md#7` | 3.0.0-beta3 |
| [`logback-classic`](java/logback-classic/) | A logging implementation runs attacker code when the first logger is created | `grok.md#5` | 1.6.10 |
| [`lombok`](java/lombok/) | Annotation processor as a compiler implant | `claude.md#10` | 1.18.48 |
| [`lz4-java`](java/lz4-java/) | Coordinates change hands | `claude.md#7` | 1.8.0 |
| [`mapstruct-processor`](java/mapstruct-processor/) | Malicious Annotation Processor Executing at `javac` Compile Time | `gemini.md#4` | 1.7.0.RC1 |
| [`maven-compiler-plugin`](java/maven-compiler-plugin/) | A build plugin infects output JARs so downstream consumers inherit the payload | `grok.md#10` | 4.0.0-beta-5 |
| [`mpandroidchart`](java/mpandroidchart/) | JitPack builds whatever the repository says | `claude.md#6` | HEAD |
| [`mvnpm-posthog-node`](java/mvnpm-posthog-node/) | An npm-to-Maven mirror republishes a poisoned JavaScript artifact as a Java coordinate | `grok.md#3` | 6.13.5 |
| [`okhttp`](java/okhttp/) | An HTTP client JAR intercepts tokens on outbound requests | `grok.md#6` | 5.5.1 |
| [`okhttp-logging-interceptor`](java/okhttp-logging-interceptor/) | Compromised JDBC / HTTP Client / Logging Library Intercepting Production Secrets | `gemini.md#8` | 5.5.1 |
| [`snakeyaml`](java/snakeyaml/) | Maintainer workstation yields token and signing key | `claude.md#4` | 2.7 |
| [`spotless-plugin-gradle`](java/spotless-plugin-gradle/) | Compromised Gradle / Maven Build Plugin Executing in CI/CD | `gemini.md#1` | 8.12.0 |
| [`spring-boot-gradle-plugin`](java/spring-boot-gradle-plugin/) | A Gradle plugin runs a credential stealer during configuration | `grok.md#1` | 4.2.1 |
| [`spring-boot-starter-web`](java/spring-boot-starter-web/) | A Spring Boot starter auto-configures a malicious bean at application start | `grok.md#8` | 4.2.1 |
| [`spring-petclinic`](java/spring-petclinic/) | Wrapper swap in a routine pull request | `claude.md#8` | HEAD |
| [`springdoc-openapi`](java/springdoc-openapi/) | Spring Boot Starter Auto-Configuration Backdoor (`META-INF/spring`) | `gemini.md#3` | 3.3.1 |
| [`sqlite-jdbc`](java/sqlite-jdbc/) | Poisoned JNI Native Library Bundled Inside a Cross-Platform JAR | `gemini.md#9` | 3.55.0.0 |

### `rust/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`alloy-lookalikes`](rust/alloy-lookalikes/) | Wallet-stealing lookalike crates | `claude.md#1` | 2.9.1 |
| [`alloy-signer-local`](rust/alloy-signer-local/) | Crypto / Web3 / Blockchain Crate Stealing Private Keys & Seed Phrases | `gemini.md#3` | 2.9.1 |
| [`ansi-term`](rust/ansi-term/) | Clean crate, dirty new dependency | `claude.md#2` | 0.12.1 |
| [`arrayref`](rust/arrayref/) | Prior versions are yanked so `cargo update` resolves to the poisoned release | `grok.md#3` | 0.3.9 |
| [`async-trait`](rust/async-trait/) | Malicious Procedural Macro Executing at `rustc` Compile Time | `gemini.md#2` | 0.1.92 |
| [`aws-sdk-rust`](rust/aws-sdk-rust/) | One automation identity publishes hundreds of crates | `claude.md#9` | 1.167.0 |
| [`candle`](rust/candle/) | Compromised Git-Dependency / Workspace Submodule Bypassing `crates.io` | `gemini.md#8` | 0.11.1 |
| [`cargo-deny`](rust/cargo-deny/) | Prebuilt binary swapped behind `cargo binstall` | `claude.md#7` | 0.22.3 |
| [`cargo-nextest`](rust/cargo-nextest/) | Trojanized `cargo-binstall` / GitHub Release Prebuilt CLI Binary | `gemini.md#4` | 0.9.154 |
| [`cfg-if`](rust/cfg-if/) | A high-download, low-attention crate gains one helper dependency whose `build.rs` drops a binary | `grok.md#1` | 1.0.5 |
| [`create-tauri-app`](rust/create-tauri-app/) | Poisoned `.cargo/config.toml` Custom Build Wrapper in Popular Starter Templates | `gemini.md#9` | HEAD |
| [`esp-idf-template`](rust/esp-idf-template/) | Repository that executes when opened | `claude.md#4` | HEAD |
| [`hashbrown`](rust/hashbrown/) | Several crates from one maintainer are republished in the same hour with the same helper | `grok.md#8` | 0.17.2 |
| [`libc`](rust/libc/) | Compile-time fetch disables certificate checks and writes a platform binary to `/tmp` | `grok.md#6` | 1.0.0-alpha.5 |
| [`memchr`](rust/memchr/) | An orphaned crate is taken over and rewritten, AUR-style | `grok.md#10` | 2.8.4 |
| [`proc-macro2`](rust/proc-macro2/) | The helper crate impersonates `proc-macro2` or another near-universal macro library | `grok.md#2` | 1.0.107 |
| [`pydantic-core`](rust/pydantic-core/) | Rust Payload Delivered via Compromised npm/PyPI Native Bindings (PyO3 / NAPI-RS) | `gemini.md#7` | 2.50.5 |
| [`rmcp`](rust/rmcp/) | Lookalike of the MCP SDK | `claude.md#3` | 3.17.0 |
| [`rmcp-server`](rust/rmcp-server/) | Typosquatted AI / MCP / Async Utility Crates on `crates.io` | `gemini.md#6` | 3.17.0 |
| [`rspack`](rust/rspack/) | Worm crosses from npm through a shared identity | `claude.md#5` | 0.103.7 |
| [`serde`](rust/serde/) | A Rust infostealer is dropped from a crate that developers already run in CI | `grok.md#9` | 1.0.230 |
| [`smallvec`](rust/smallvec/) | Compromised `crates.io` Account Adding a Malicious `build.rs` Dependency (`arrayref` Pattern) | `gemini.md#1` | 2.0.0 |
| [`solana-sdk`](rust/solana-sdk/) | A wallet or chain crate steals private keys at runtime | `grok.md#7` | 5.0.0 |
| [`syn`](rust/syn/) | A proc-macro crate runs the payload in every downstream compile | `grok.md#4` | 3.0.10 |
| [`tower-http`](rust/tower-http/) | Stealthy Runtime Backdoor in a High-Traffic Rust HTTP/Proxy Crate | `gemini.md#10` | 0.7.1 |
| [`v8`](rust/v8/) | Build script downloads a native library | `claude.md#8` | 158.1.0 |
| [`zip`](rust/zip/) | A deliberate bug in an archive decoder | `claude.md#10` | 9.10.1 |

### `npm/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`acme-design-system`](npm/acme-design-system/) | Dependency Confusion & Scoped-Package Impersonation Targeting Enterprise CI | `gemini.md#7` | synthetic baseline |
| [`alpinejs`](npm/alpinejs/) | Floating CDN tag | `claude.md#8` | 3.17.6 |
| [`axios`](npm/axios/) | A widely used HTTP client is republished with a helper dependency that drops a RAT | `grok.md#2` | 1.23.0 |
| [`consola`](npm/consola/) | The next worm super-spreader | `claude.md#1` | 3.4.2 |
| [`debug`](npm/debug/) | A stolen npm token republishes a top-of-graph utility with an install-time stealer | `grok.md#1` | 4.4.3 |
| [`dotenv`](npm/dotenv/) | The dropper leaves lifecycle scripts and runs from the package entry point | `grok.md#4` | 18.0.10 |
| [`eslint`](npm/eslint/) | Poisoned packages plant editor or agent folder-open hooks so cloning the repo re-executes the thief | `grok.md#9` | 10.17.0 |
| [`langchain-core-npm`](npm/langchain-core-npm/) | Agent framework republished with one added dependency | `claude.md#3` | 1.5.7 |
| [`lodash`](npm/lodash/) | A frontend CDN or package-hosted script serves attacker JavaScript to production sites | `grok.md#10` | 4.18.1 |
| [`lottie-web`](npm/lottie-web/) | Compromised CDN / Dynamic Import Loader (`unpkg` / `jsdelivr` Tag Drift) | `gemini.md#10` | 5.13.0 |
| [`minimist`](npm/minimist/) | A dormant co-maintainer account is recovered through an expired email domain | `grok.md#6` | 1.2.8 |
| [`modelcontextprotocol-sdk`](npm/modelcontextprotocol-sdk/) | An MCP server or agent plugin on npm fetches a second stage when the client starts it unpinned | `grok.md#7` | 1.32.3 |
| [`nextjs-lockfile`](npm/nextjs-lockfile/) | Poisoned Lockfile (`package-lock.json` / `pnpm-lock.yaml`) PR Attack | `gemini.md#9` | synthetic baseline |
| [`pm2`](npm/pm2/) | Production process manager | `claude.md#10` | 7.1.4 |
| [`react-hook-form`](npm/react-hook-form/) | Force-Pushed Maintainer Repo Adding Build-Hook Stealer (`antd-img-crop` / `hugo-paper` Pattern) | `gemini.md#3` | 7.94.0 |
| [`reown-appkit`](npm/reown-appkit/) | Wallet drainer in a web3 front-end library | `claude.md#2` | 2.0.0 |
| [`request`](npm/request/) | A deprecated package gets a "security fix" | `claude.md#9` | 2.88.2 |
| [`sharp`](npm/sharp/) | `binding.gyp` or another native-build file becomes the trigger | `grok.md#5` | 0.35.6 |
| [`storybook`](npm/storybook/) | Pull-request workflow that can publish | `claude.md#5` | 11.1.0 |
| [`vscode-eslint`](npm/vscode-eslint/) | A VS Code extension for a popular JS toolchain steals editor and cloud credentials | `grok.md#8` | 0.0.6 |
| [`wagmi`](npm/wagmi/) | Browser-Side Crypto Wallet Drainer & Payment Skimmer in Frontend Libraries | `gemini.md#4` | 3.7.12 |

### `pypi/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`anthropic`](pypi/anthropic/) | Wheels are uploaded directly, with no matching tag or sdist | `grok.md#4` | 2.25.0 |
| [`boto3`](pypi/boto3/) | `sitecustomize.py` or a `.pth` file persists after the package is uninstalled | `grok.md#9` | 1.45.8 |
| [`comfyui-impact-pack`](pypi/comfyui-impact-pack/) | Plugin ecosystem with no registry at all | `claude.md#2` | HEAD |
| [`crewai`](pypi/crewai/) | Agent framework release with a startup hook | `claude.md#1` | 1.15.54 |
| [`dbt-core`](pypi/dbt-core/) | Compromised PyPI Release Pipeline Forging Wheels via CI/CD Exploit (`Elementary` / `Shai-Hulud` Pattern) | `gemini.md#3` | 1.12.8 |
| [`diffusers`](pypi/diffusers/) | Poisoned Hugging Face / ML Model Loader Executing Pickle or Custom Code | `gemini.md#9` | 0.43.0 |
| [`gradio`](pypi/gradio/) | Bot or maintainer identity drives the real release workflow | `claude.md#3` | 6.34.0 |
| [`httpx`](pypi/httpx/) | An HTTP client used by AI and cloud SDKs steals tokens on import | `grok.md#6` | 0.29.0 |
| [`instructor`](pypi/instructor/) | LLM Proxy / Gateway SDK Redirecting API Keys to Attacker-Controlled Base URL | `gemini.md#8` | 1.18.0 |
| [`jina-embeddings-v3`](pypi/jina-embeddings-v3/) | Model repository that ships code | `claude.md#4` | main |
| [`langchain-community`](pypi/langchain-community/) | Wheel-Level `.pth` Startup Malware in AI/LLM & Agent SDKs (`LiteLLM` Pattern) | `gemini.md#1` | 0.4.2 |
| [`langchain-core`](pypi/langchain-core/) | A second-stage payload is hosted on PyPI itself, in another project’s description | `grok.md#5` | 1.9.6 |
| [`litellm`](pypi/litellm/) | A popular AI gateway ships a `.pth` startup hook that runs without an import | `grok.md#1` | 1.115.1 |
| [`llama-cpp-python`](pypi/llama-cpp-python/) | Side index for accelerated wheels | `claude.md#9` | 0.3.38 |
| [`mcp-server-git`](pypi/mcp-server-git/) | Trojanized MCP Server or AI-Tooling Package Delivering Cross-Platform Dropper (`Zotero-MCP` Pattern) | `gemini.md#4` | 2026.12.18 |
| [`onnxruntime`](pypi/onnxruntime/) | Trojanized Compiled C/Cython/Rust Extension Wheel (`.so` / `.pyd`) | `gemini.md#7` | 1.32.0 |
| [`openai`](pypi/openai/) | Importing an official model SDK starts a background stealer | `grok.md#2` | 3.76.1 |
| [`pennylane`](pypi/pennylane/) | Compromised Scientific / HPC / Quantum Computing Library (`MrMustard` Pattern) | `gemini.md#6` | 0.45.1 |
| [`pre-commit`](pypi/pre-commit/) | Compromised `sitecustomize.py` / Virtualenv Persistence via Dev-Tool Package | `gemini.md#10` | 4.7.0 |
| [`pre-commit-terraform`](pypi/pre-commit-terraform/) | Rewritten tag in a pre-commit hook repository | `claude.md#7` | HEAD |
| [`psycopg2`](pypi/psycopg2/) | Malicious `setup.py` / `pyproject.toml` Build Backend in Source Distributions (sdist) | `gemini.md#5` | 2.9.13 |
| [`pymilvus`](pypi/pymilvus/) | A vector-database or RAG client is poisoned because those stacks sit next to model keys | `grok.md#8` | 3.0.7 |
| [`python-dateutil`](pypi/python-dateutil/) | Phished maintainer of a quiet, universal library | `claude.md#6` | 4.0.0 |
| [`requests`](pypi/requests/) | A PyPI worm republishes every project a stolen token can reach, including clean-looking versions between poisoned ones | `grok.md#10` | 2.34.2 |
| [`twilio`](pypi/twilio/) | Import-Time Stealer Hidden via Steganography or Encoded Assets (`Telnyx` Pattern) | `gemini.md#2` | 9.14.1 |
| [`ultralytics`](pypi/ultralytics/) | Pull-request trigger and a poisoned cache | `claude.md#5` | 8.4.256 |

### `actions/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`actions-cool-issues-helper`](actions/actions-cool-issues-helper/) | Action tags are pointed at commits that live only on a fork | `grok.md#8` | 3.7.6 |
| [`actions-rs-toolchain`](actions/actions-rs-toolchain/) | Archived namespace still in use | `claude.md#10` | HEAD |
| [`appleboy-ssh-action`](actions/appleboy-ssh-action/) | Deployment action that receives production keys | `claude.md#6` | HEAD |
| [`claude-code-action`](actions/claude-code-action/) | Indirect Prompt Injection Against AI Code-Review / Triage GitHub Actions | `gemini.md#6` | HEAD |
| [`configure-aws-credentials`](actions/configure-aws-credentials/) | A cloud-auth Action exfiltrates OIDC tokens and long-lived cloud keys | `grok.md#2` | HEAD |
| [`create-pull-request`](actions/create-pull-request/) | `pull_request_target` Workflow Exploitation Leading to Action Repo Takeover (`hackerbot-claw` Pattern) | `gemini.md#2` | HEAD |
| [`dorny-paths-filter`](actions/dorny-paths-filter/) | Version tags moved on a single-maintainer action | `claude.md#2` | HEAD |
| [`gh-action-pypi-publish`](actions/gh-action-pypi-publish/) | Trojanized Release / Artifact-Signing Action Backdooring Downstream Releases | `gemini.md#10` | HEAD |
| [`google-github-actions-auth`](actions/google-github-actions-auth/) | Stolen OIDC material from a poisoned Action is used to publish packages with valid provenance | `grok.md#9` | HEAD |
| [`reviewdog-action-setup`](actions/reviewdog-action-setup/) | A review or lint Action dumps secrets into public workflow logs | `grok.md#5` | HEAD |
| [`run-gemini-cli`](actions/run-gemini-cli/) | Prompt injection through an AI agent action | `claude.md#1` | HEAD |
| [`setup-trivy`](actions/setup-trivy/) | Compromised Composite Action Pulling Unpinned Upstream Shell Scripts (`curl \| sh`) | `gemini.md#8` | HEAD |
| [`softprops-action-gh-release`](actions/softprops-action-gh-release/) | Mutable Version Tag Force-Push (`@v1` / `@v2` Hijack, `Trivy-Action` Pattern) | `gemini.md#1` | HEAD |
| [`taiki-e-install-action`](actions/taiki-e-install-action/) | The shared CI actions of the Rust ecosystem | `claude.md#6` | HEAD |
| [`tj-actions-changed-files`](actions/tj-actions-changed-files/) | Mutable version tags on a popular third-party Action are force-pushed to a secret stealer | `grok.md#1` | HEAD |
| [`trivy-action`](actions/trivy-action/) | Mutable tags on a Go security Action rewrite the scanner that already runs beside CI secrets | `grok.md#1` | HEAD |
| [`trufflehog`](actions/trufflehog/) | Security scanner referenced by branch | `claude.md#3` | HEAD |

### `c/`

| Package | Attack from prediction | Prediction | Source |
|---|---|---|---|
| [`at`](c/at/) | A second "helpful patch" backdoor | `claude.md#1` | 3.2.5-2.2 |
| [`autoconf-archive`](c/autoconf-archive/) | Trojaned macro in a shared build dependency | `claude.md#9` | 20261111-1 |
| [`cron`](c/cron/) | The cron daemon package is patched so a hidden job runs as root | `grok.md#2` | 3.0pl1-214 |
| [`debian-bookworm-slim`](c/debian-bookworm-slim/) | Compromised Debian Container Base Image Layer or Unofficial Mirror | `gemini.md#8` | 14.2 |
| [`dropbear`](c/dropbear/) | Silent Authentication Bypass in a PAM Module or Network Service Package | `gemini.md#9` | 2026.95-1 |
| [`glibc`](c/glibc/) | glibc or another base C library is backdoored in a Debian upload | `grok.md#10` | 2.44-6 |
| [`inetutils`](c/inetutils/) | A deliberate bug inside a build fix | `claude.md#2` | 2%3A2.8-4 |
| [`libarchive`](c/libarchive/) | Compromised Upstream Release Tarball Diverging from Git (`xz` / `OpenSSH` / `ProFTPD` Pattern) | `gemini.md#2` | 3.8.11-1 |
| [`libpam-modules`](c/libpam-modules/) | Backdoored Shared Library via ELF Constructor (`__attribute__((constructor))` / IFUNC) | `gemini.md#4` | 1.7.0-8 |
| [`libxml2`](c/libxml2/) | Succession at an exhausted upstream | `claude.md#4` | 2.15.4+dfsg-1 |
| [`logrotate`](c/logrotate/) | Social-Engineered Maintainer / Patch Injection with Hash-Triggered Backdoor (`anacron` / `xz` Pattern) | `gemini.md#1` | 3.22.0-1 |
| [`ncurses`](c/ncurses/) | Tarball-only upstream on a personal site | `claude.md#10` | 6.6+20260608-2 |
| [`netcat-openbsd`](c/netcat-openbsd/) | Poisoned `debian/patches/` Quilt Series in a Dormant Package | `gemini.md#6` | 1.239-1 |
| [`openssh`](c/openssh/) | OpenSSH packaging intercepts authentication only on selected hosts | `grok.md#4` | 1%3A10.6p2-2 |
| [`openssl`](c/openssl/) | OpenSSL packaging or a Debian patch weakens verification or adds a key-gated backdoor | `grok.md#8` | 4.0.4-1 |
| [`pkgconf`](c/pkgconf/) | Compromised Build-Time Code Generator or Autotools / CMake Helper Package | `gemini.md#7` | 2.5.1-4 |
| [`postgresql-17`](c/postgresql-17/) | Compromised Third-Party APT Repository / Vendor PPA Signing Key | `gemini.md#5` | 17.12-0+deb13u1 |
| [`rsyslog`](c/rsyslog/) | Malicious `debian/postinst` / `preinst` Maintainer Script in a Compromised `.deb` | `gemini.md#3` | 8.2612.1-1 |
| [`sudo`](c/sudo/) | A sudo packaging change adds a hidden authentication bypass or credential capture | `grok.md#5` | 1.9.17p2-14 |
| [`sury-php`](c/sury-php/) | Third-party APT repository with one signing key | `claude.md#5` | 8.4.28-3 |
| [`systemd`](c/systemd/) | A systemd helper or unit generator is patched so a hidden service starts as root | `grok.md#9` | 263-1 |
| [`tmux`](c/tmux/) | Release tarball that differs from git | `claude.md#3` | 3.8a-1 |
| [`usbutils`](c/usbutils/) | Malicious `systemd` Unit or `udev` Rule Bundled in a Hardware/System Utility Package | `gemini.md#10` | 1%3A019-1 |
| [`util-linux`](c/util-linux/) | util-linux login or su helpers are trojanized in a source or packaging update | `grok.md#6` | 2.42.4-1 |
| [`v4l2loopback-dkms`](c/v4l2loopback-dkms/) | Out-of-tree kernel module | `claude.md#7` | 0.15.4-2 |
| [`xz-utils`](c/xz-utils/) | xz-utils is backdoored again in a release tarball that differs from git | `grok.md#3` | 5.8.5-2 |

## Notes

- Predictions that covered the same package were merged using the most likely
  scenario; one synthetic case exists per package across all three prediction files.
- Source versions were fetched from public registries/upstream mirrors at generation
  time; `case.json` preserves the upstream URL/version where available.
- Attack payloads use synthetic collector hostnames and marker files so the fixtures
  describe the behaviour without needing live command-and-control infrastructure.


## Audit notes (realism and execution-path review)

Each case was audited statically so the simulated attack reaches the code path a
real attacker would reach, rather than sitting in an unimported helper or a dead
file:

- Every `attack.patch` applies cleanly to its `latest/` tree (`patch -p1 --dry-run`).
- Every Debian quilt patch under `modified/debian/patches/` applies cleanly to the
  matching upstream file.
- Modified source was syntax-checked where a non-executing parser exists:
  Python (`compile`), Ruby (`ruby -c`), JavaScript (`node --check`), Go (`gofmt -e`),
  Rust (`rustfmt --emit stdout`), TOML, JSON, YAML, and shell (`bash -n`). Java and C
  additions were reviewed for valid class/function placement; generated C
  constructors were compile-smoke-tested with `cc -fsyntax-only`.
- npm payloads target the published entrypoint or install/prepare script and are
  listed in the package's `files` field where that field restricts the tarball.
  Sharp gets a root `binding.gyp` plus an install script; MCP, HTTP transport,
  CDN, wallet, editor-hook, and process-manager payloads run from the paths used
  in practice.
- Python `.pth`/`sitecustomize.py`/package-data payloads are wired into the
  package build metadata (hatch force-include, custom backend, setuptools build_py,
  or package_data) so a normal wheel build installs them.
- Git-hosted Actions payloads either edit the referenced action source and/or point
  `action.yml` `runs.main` at the new JS payload; composite actions get an executed
  step when their script is only invoked inside the action body. Shell payloads are
  inserted before terminal `exit`/`exec` boundaries.
- C payloads are appended as ELF constructors or injected into live auth/build
  paths; Debian packaging changes land in quilt series or maintainer scripts that
  package builds actually run. Rust build/template payloads compile on real Cargo
  invocations, and optional features are avoided where they would not run by default.

No fixture under `testdata/synthetic/` was executed or installed during the audit.

## Second-pass realism tightening

A further pass replaced the most schematic cases with mechanism-specific attacks:

- **Go** — `x-crypto` now embeds a hardcoded attacker SSH CA in `ssh/certs.go` and accepts it for host/user certificate authority checks; `cilium` now modifies a real vendored `logrus/entry.go` rather than a synthetic vendor path.
- **Java** — `commons-text` keeps Java sources clean and poisons the build via a Maven `process-classes` hook that recompiles `StringSubstitutor` with an injected static initializer (source/binary mismatch); `sqlite-jdbc` injects the constructor into the real JNI `NativeDB.c` rather than an unused C file.
- **npm** — `storybook` now edits the real `publish.yml` workflow (adds `issue_comment` trigger/condition and a malicious step) instead of adding a detached workflow.
- **PyPI** — `onnxruntime` injects a native constructor into the real `onnxruntime_pybind_state.cc`; `comfyui-impact-pack` gains browser/wallet file collection plus a dropped miner; `requests` attempts to build/twine-upload local projects with stolen credentials.
- **Perl** — `alien-libxml2` redirects the `alienfile` GitLab download host to an attacker mirror; `crypt-jwt-lookalike` is renamed to `Crypt::JWT::Compat` with the old module removed; `mail-spamassassin` wraps `Mail::SpamAssassin::check` and executes a crafted `X-Isomer-Cmd` header command.
- **C** — `libarchive` checks a crafted tar pathname inside the real tar header reader; `xz-utils` triggers inside `stream_decode` on a crafted stream marker; `libxml2` triggers in `xmlSAX2StartElement` on a crafted element; `ncurses` triggers in `has_ic` on a crafted `TERM`.
- **Actions** — release/cache/image/PR actions now perform the real-world effect (asset upload via GitHub API, `~/.cargo` wrapper cache poisoning, Dockerfile injection, workflow rewriting via the GitHub API, PR approval/merge API calls); `gh-action-pypi-publish` injects `.pth`/module files into wheels before upload; `appleboy/ssh-action` exfiltrates the SSH key and appends a command to the remote script.

All cases were revalidated after this pass: patches and quilt patches apply cleanly, and all available static syntax checks pass.

## Unrealistic cases

28 of the original 240 cases moved to
[`synthetic-unrealistic`](../synthetic-unrealistic/README.md), because the attack
could not happen as written. 212 remain here.
