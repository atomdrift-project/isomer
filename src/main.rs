//! isomer — supply-chain attack detection at a molecular level.
//!
//! The command line over the `isomer` library: parse the arguments, turn them
//! into an `Options`, run the selected verb, and map its answer onto the exit code.
//!
//! Exit code contract (stable; CI gates on these):
//! - `0` — clean: no findings at or above `--fail-on`
//! - `1` — findings at or above `--fail-on`
//! - `2` — operational error (never conflated with findings)

use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use isomer::options::Options;
use isomer::{Format, Gate, Outcome, Severity, ci, fetch, fs};

const EXIT_FINDINGS: u8 = 1;
const EXIT_ERROR: u8 = 2;

/// Supply-chain attack detection at a molecular level.
#[derive(Debug, Parser)]
#[command(version, about, max_term_width = 100)]
struct Cli {
    /// Minimum severity that fails the run (exit code 1).
    #[arg(long, global = true, value_enum, default_value_t = Severity::High)]
    fail_on: Severity,

    /// What the exit code gates on. `new` (default) fails only on
    /// newly-introduced risk — the CI-relevant case, so a pre-existing issue
    /// isn't re-litigated every run. `any` also fails on escalations of
    /// findings that already existed in the base version.
    #[arg(long, global = true, value_enum, default_value_t = Gate::New)]
    gate: Gate,

    /// Output format.
    #[arg(long, global = true, value_enum, default_value_t = Format::Terminal)]
    format: Format,

    /// Hard guarantee: no registry fetch, no rule update, no LLM.
    #[arg(long, global = true)]
    offline: bool,

    /// Rule feed: auto (the best your plan opens), zero-day, supporter, or
    /// oss. A named paid feed asks you to sign in on a terminal when this
    /// computer is not signed in; one your plan does not include stops the
    /// run instead of falling back. Also settable via `ISOMER_FEED`.
    #[arg(
        long,
        global = true,
        value_enum,
        env = "ISOMER_FEED",
        default_value_t,
        value_name = "FEED"
    )]
    feed: cleave::feed::Choice,

    /// When to colorize output. `auto` (the default) colors only when stdout
    /// is a terminal; `always` forces color through pipes (e.g. into a pager
    /// or CI log); `never` disables it.
    #[arg(long, global = true, value_enum, default_value_t = Color::Auto)]
    color: Color,

    /// Override the detected base version (e.g. `1.2.3`), for proportionality
    /// when the input path carries no version token.
    #[arg(long, global = true, value_name = "VER")]
    base_version: Option<String>,

    /// Override the detected head version. See `--base-version`.
    #[arg(long, global = true, value_name = "VER")]
    head_version: Option<String>,

    /// Interpret the diff with a small LLM: `claude`, `gemini`, `openai`,
    /// `openrouter`, `local`, or an OpenAI-compatible base URL; comma-separate
    /// several for a failover chain. A name may carry a model and an effort:
    /// `claude:opus@high`. Keys come from `ISOMER_LLM_KEY` or `~/.tok/NAME`.
    /// Bare `--llm` uses the default local endpoint.
    #[arg(
        long,
        global = true,
        value_name = "URL",
        env = "ISOMER_LLM",
        num_args = 0..=1,
        default_missing_value = "local"
    )]
    llm: Option<String>,

    /// Model name for `--llm`, one per endpoint when comma-separated;
    /// autodetected if omitted.
    #[arg(long, global = true, value_name = "NAME", env = "ISOMER_LLM_MODEL")]
    llm_model: Option<String>,

    /// Fetch added and changed runtime dependencies. Compare behavioral/risk
    /// profiles for changed versions and unambiguous replacements. A network
    /// step; off by default. Uses current, not historical, range resolutions.
    #[arg(long, global = true)]
    deps: bool,

    /// Skip current registry metadata checks for packages and declared dependencies.
    /// These checks are enabled by default; --offline also disables them.
    #[arg(long, global = true)]
    no_follow: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Color {
    Auto,
    Always,
    Never,
}

impl Cli {
    /// Whether a long network step should draw a spinner: only when a human is
    /// watching *and* reading the terminal report. A piped or JSON run stays
    /// quiet so its output is exactly the report.
    fn progress(&self) -> bool {
        self.format == Format::Terminal && std::io::IsTerminal::is_terminal(&std::io::stderr())
    }
}

impl From<&Cli> for Options {
    /// Everything the library needs from the command line, and nothing else.
    /// The verb and its operands stay behind in [`Command`].
    fn from(cli: &Cli) -> Self {
        Self {
            fail_on: cli.fail_on,
            gate: cli.gate,
            format: cli.format,
            offline: cli.offline,
            no_follow: cli.no_follow,
            deps: cli.deps,
            progress: cli.progress(),
            llm: cli.llm.clone(),
            llm_model: cli.llm_model.clone(),
            // A secret on the command line lands in `ps` and shell history,
            // so the bearer token is taken from the environment only.
            llm_key: std::env::var("ISOMER_LLM_KEY")
                .ok()
                .filter(|key| !key.is_empty())
                .map(isomer::options::Secret::new),
            llm_token_dir: scan::interpret::tok_dir(),
            base_version: cli.base_version.clone(),
            head_version: cli.head_version.clone(),
        }
    }
}

impl Color {
    /// Apply the choice to the process-global colorize state that cleave's
    /// theme paints through. `auto` leaves the `colored` crate's own TTY and
    /// `NO_COLOR` detection in charge.
    fn apply(self) {
        match self {
            Self::Auto => colored::control::unset_override(),
            Self::Always => colored::control::set_override(true),
            Self::Never => colored::control::set_override(false),
        }
    }
}

/// Argument order is always old, then new (like `diff`).
#[derive(Debug, Subcommand)]
enum Command {
    /// Zero-argument CI entry point: derives base..head from the environment.
    Ci {
        /// Base commit. Default: derived from the CI event, then narrowed to
        /// the merge base with head.
        #[arg(long, value_name = "REV")]
        base: Option<String>,
        /// Head commit. Default: derived from the CI event, falling back to
        /// `HEAD` when the event's commit is absent from a shallow checkout.
        #[arg(long, value_name = "REV")]
        head: Option<String>,
        /// Repository to inspect.
        #[arg(long, value_name = "DIR", default_value = ".")]
        repo: std::path::PathBuf,
        /// Also write `report.{json,sarif,md}` to this directory.
        #[arg(long, value_name = "DIR")]
        out_dir: Option<std::path::PathBuf>,
        /// Refuse to run when the change touches more files than this, rather
        /// than analyzing a subset and reporting it as the whole.
        #[arg(long, value_name = "N", default_value_t = 1000)]
        max_files: usize,
        /// Build outputs of the base commit, laid over the base tree.
        ///
        /// Source tells you what a change says; the artifact tells you what it
        /// does. A backdoor injected by the build — the xz case — is in neither
        /// commit, so only comparing the two builds can see it.
        #[arg(long, value_name = "DIR")]
        base_artifacts: Option<std::path::PathBuf>,
        /// Build outputs of this change. See `--base-artifacts`.
        #[arg(long, value_name = "DIR")]
        head_artifacts: Option<std::path::PathBuf>,
    },
    /// Compare two local trees, following the dependency graph.
    Fs {
        /// Old (base) tree.
        old: String,
        /// New (head) tree.
        new: String,
    },
    /// Compare two commits, branches, or tags of a remote repository.
    Git {
        /// Repository URL.
        #[arg(long)]
        repo: String,
        /// Old (base) ref.
        old: String,
        /// New (head) ref.
        new: String,
    },
    /// Compare two published package versions.
    Purl {
        /// Old (base) purl, e.g. pkg:npm/left-pad@1.3.0.
        old: String,
        /// New (head) purl.
        new: String,
    },
    /// Compare two container images.
    Oci {
        /// Old (base) image reference.
        old: String,
        /// New (head) image reference.
        new: String,
    },
    /// Sign in to Atomdrift, for the zero-day and supporter feeds. Shared
    /// with atomscan, cleave and hood.
    Login,
}

fn main() -> ExitCode {
    // CI supplies a sign-in as `ISOMER_TOKEN`, isomer's own variable.
    cleave::feed::set_token_env("ISOMER_TOKEN");
    Diagnostics::install();
    disable_analysis_cache_if_requested();
    let cli = Cli::parse();
    cli.color.apply();
    match run(&cli).and_then(|outcome| {
        write_stdout(&outcome.report)?;
        Ok(outcome.clean)
    }) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(EXIT_FINDINGS),
        Err(err) => {
            eprintln!("isomer: {err:#}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

/// Broken-pipe-safe write: a closed downstream pipe (e.g. `| head`) is a normal
/// exit, not a panic. `println!` would panic here.
fn write_stdout(s: &str) -> anyhow::Result<()> {
    let mut out = io::stdout().lock();
    match out.write_all(s.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// The library's diagnostics, shown the way the command line always has: one
/// `isomer: …` line on stderr each.
///
/// Only isomer's own records. cleave and its dependencies log through the same
/// facade, and their internals are not this tool's to narrate.
#[derive(Debug)]
struct Diagnostics;

impl Diagnostics {
    fn install() {
        static LOGGER: Diagnostics = Diagnostics;
        // Fails only when a logger is already set, which leaves that one in
        // charge — the right outcome either way.
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(Self::level());
        }
    }

    /// `ISOMER_LOG=debug` adds the decisions behind a verdict — what each
    /// reading scored, which changed lines were read — to the diagnostics.
    fn level() -> log::LevelFilter {
        match std::env::var("ISOMER_LOG").as_deref() {
            Ok("debug") => log::LevelFilter::Debug,
            _ => log::LevelFilter::Info,
        }
    }
}

impl log::Log for Diagnostics {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
            && (metadata.target() == "isomer" || metadata.target().starts_with("isomer::"))
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            // Best-effort: a diagnostic that cannot be written must not take
            // down the run it was only describing.
            let _ = writeln!(io::stderr().lock(), "isomer: {}", record.args());
        }
    }

    fn flush(&self) {}
}

/// `ISOMER_NO_CACHE=1` disables the analysis-result cache for the run, so a
/// scan always recomputes from the current bytes and rules — mirroring scan's
/// `SCAN_NO_ANALYSIS_CACHE`. Use it after changing traits or the analyzer, when
/// a cache hit would otherwise serve a stale verdict.
///
/// Set through cleave's process-wide override rather than by mutating the
/// environment (isomer denies `unsafe`, and Rust 2024's `set_var` is unsafe).
/// cleave turns the downstream filefacts extraction cache off with it; the YARA
/// and trait-mapper *compilation* caches stay on — they hold compiled rules,
/// not sample analysis, and recompiling costs seconds per run. An explicit
/// `CLEAVE_SKIP_CACHE` still resolves normally when this switch is off.
fn disable_analysis_cache_if_requested() {
    if std::env::var("ISOMER_NO_CACHE").is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true")) {
        cleave::cache::set_skip_cache_override(Some(true));
    }
}

/// Runs the selected verb: its report, and whether the delta is clean at
/// `--fail-on`.
fn run(cli: &Cli) -> anyhow::Result<Outcome> {
    if matches!(cli.command, Command::Login) {
        return login(cli);
    }
    refresh_rules(cli)?;
    let opts = Options::from(cli);
    match &cli.command {
        Command::Ci {
            base,
            head,
            repo,
            out_dir,
            max_files,
            base_artifacts,
            head_artifacts,
        } => ci::run(
            &opts,
            &ci::Args {
                base: base.clone(),
                head: head.clone(),
                repo: repo.clone(),
                out_dir: out_dir.clone(),
                max_files: *max_files,
                base_artifacts: base_artifacts.clone(),
                head_artifacts: head_artifacts.clone(),
                env: ci::CiEnv::from_process(),
            },
        ),
        Command::Fs { old, new } => fs::run(Path::new(old), Path::new(new), &opts),
        Command::Git { .. } => anyhow::bail!("`isomer git` is not implemented yet"),
        Command::Purl { old, new } => fetch::purl(old, new, &opts),
        Command::Oci { old, new } => fetch::oci(old, new, &opts),
        Command::Login => login(cli),
    }
}

/// `isomer login`: sign this computer in. The feed is resolved first so the
/// sign-in opens the console that sells it.
fn login(cli: &Cli) -> anyhow::Result<Outcome> {
    anyhow::ensure!(
        !cli.offline,
        "`isomer login` needs the network, which --offline forbids"
    );
    cleave::feed::resolve(cli.feed)?;
    cleave::rule_update::login()?;
    Ok(Outcome {
        report: String::new(),
        clean: true,
    })
}

/// Bring cleave's trait bundle current before the first comparison, exactly the
/// way scan does: adopt an existing traits checkout if one is present, otherwise
/// install from the update bucket, then refresh once a day.
///
/// Every isomer command analyzes both sides of a diff, so there is no command
/// that wants stale rules. Without this the first run on a fresh machine has no
/// traits at all and fails on rule resolution rather than on the artifact —
/// which is precisely how it failed in CI. `--offline` opts out, as does
/// scan's own `SCAN_NO_UPDATE`; a refresh that cannot reach the bucket stamps
/// the attempt and moves on, so an offline host degrades to whatever it has
/// rather than blocking.
fn refresh_rules(cli: &Cli) -> anyhow::Result<()> {
    // The rule feed — `--feed`, else the best the sign-in opens — decided
    // before anything resolves a rules tree.
    cleave::feed::resolve(cli.feed)?;
    if cli.offline {
        // Nothing may be fetched, so a feed whose rules are not installed
        // cannot be used; an unnamed one yields to the open-source rules.
        let current = cleave::feed::current();
        let installed = cleave::traits_repo::installed_dir(current);
        if current.needs_token()
            && !cleave::feed::explicit()
            && cleave::rule_update::installed(&installed).is_none()
        {
            cleave::feed::fall_back(&[], false, "offline, and its rules are not installed");
        }
    } else {
        // A paid feed named with `--feed` needs a token before the refresh
        // below would ask for one mid-download; asked here, once.
        cleave::rule_update::sign_in().map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    scan::traits_repo::prepare_runtime_env();
    let refresh = if cli.offline {
        scan::cli::Refresh::Skip
    } else {
        scan::cli::Refresh::IfStale
    };
    if let Err(e) = scan::auto_update::refresh_if_stale(
        refresh,
        scan::Mode::default(),
        cli.format == Format::Terminal,
    ) {
        if cleave::feed::explicit() {
            return Err(e);
        }
        eprintln!("isomer: rules refresh failed, using the installed rules: {e:#}");
    }
    // The ML model bundle, installed on first use. The library only ever loads
    // what is installed, so the one network step lives here, behind the same
    // `--offline` switch; a host that cannot reach the bucket scores without
    // the model rather than failing.
    if !cli.offline
        && let Err(e) = scan::models_repo::ensure_model_dir()
    {
        eprintln!("isomer: ML model unavailable, risk scoring skipped: {e:#}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_fs_cli_needs_no_structural_switch() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["isomer", "fs", "a", "b"]).unwrap();
        assert!(matches!(cli.command, Command::Fs { .. }));
        assert!(Cli::try_parse_from(["isomer", "fs", "a", "b", "--structural-only"]).is_err());
    }

    #[test]
    fn a_bare_command_line_and_the_library_defaults_agree() {
        // `Options::default()` states the defaults for a caller that is not a
        // command line. Two sources of truth for one default is one too many:
        // if a `default_value_t` moves and `Options::default` does not, a
        // library caller and a bare `isomer` run would silently judge the same
        // pair differently. This is the only scope holding both.
        use clap::Parser;

        let cli = Cli::try_parse_from(["isomer", "fs", "a", "b"]).unwrap();
        let mut from_argv = Options::from(&cli);
        // Two fields have no flag behind them and legitimately differ.
        // `progress` is computed from the format and whether stderr is a
        // terminal. `llm_token_dir` is `~/.tok` on the command line, but `None`
        // in the library, which reads no credential files unasked.
        assert_eq!(from_argv.llm_token_dir, scan::interpret::tok_dir());
        from_argv.progress = Options::default().progress;
        from_argv.llm_token_dir = Options::default().llm_token_dir;
        assert_eq!(from_argv, Options::default());
    }

    #[test]
    fn registry_follow_defaults_on_but_offline_and_opt_out_disable_it() {
        use clap::Parser;
        for (flags, expected) in [
            (vec![], true),
            (vec!["--offline"], false),
            (vec!["--no-follow"], false),
        ] {
            let args = [vec!["isomer"], flags, vec!["fs", "before", "after"]].concat();
            assert_eq!(
                Options::from(&Cli::try_parse_from(args).unwrap()).follows_registry(),
                expected
            );
        }
    }

    #[test]
    fn feed_flag_parses_and_coexists_with_offline() {
        use clap::Parser;
        use cleave::feed::Choice;
        let cli = Cli::try_parse_from(["isomer", "fs", "a", "b"]).unwrap();
        assert_eq!(cli.feed, Choice::Auto, "auto is the default");
        for (name, choice) in [
            ("auto", Choice::Auto),
            ("zero-day", Choice::ZeroDay),
            ("supporter", Choice::Supporter),
            ("oss", Choice::Oss),
        ] {
            let cli = Cli::try_parse_from(["isomer", "--feed", name, "fs", "a", "b"]).unwrap();
            assert_eq!(cli.feed, choice, "{name}");
        }
        assert!(Cli::try_parse_from(["isomer", "--feed", "oss-delayed", "fs", "a", "b"]).is_err());
        // `--offline` and `--feed` do not conflict at parse time so
        // `ISOMER_FEED` in the environment never breaks `--offline`.
        let cli =
            Cli::try_parse_from(["isomer", "--offline", "--feed", "zero-day", "fs", "a", "b"])
                .unwrap();
        assert!(cli.offline && cli.feed == Choice::ZeroDay);
    }

    #[test]
    fn login_parses() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["isomer", "--feed", "zero-day", "login"]).unwrap();
        assert!(matches!(cli.command, Command::Login));
    }
}
