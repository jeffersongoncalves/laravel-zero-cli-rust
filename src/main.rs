mod out;

use clap::{CommandFactory, Parser, Subcommand};
use out::Out;
use std::path::Path;
use std::process::ExitCode;

const REPO_OWNER: &str = "jeffersongoncalves";
const REPO_NAME: &str = "laravel-zero-cli-rust";
const BIN: &str = "laravel-zero-cli";

/// Scaffold new Laravel Zero CLI projects with the release pipeline already wired.
#[derive(Parser)]
#[command(name = "laravel-zero-cli", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Scaffold a new Laravel Zero CLI project with the release pipeline (PHAR build, self-update, git-cliff changelog, CI) already wired.
    Create(CreateArgs),
    /// Update the laravel-zero-cli CLI to the latest version
    SelfUpdate {
        /// Only check for updates without installing
        #[arg(long)]
        check: bool,
    },
}

/// Fully non-interactive: every input comes from arguments/options so an AI
/// agent (or any script) can call this without a TTY. Never prompt here.
#[derive(clap::Args)]
struct CreateArgs {
    /// vendor/repo, e.g. jeffersongoncalves/deps-cli
    vendor_repo: String,
    /// short description of the CLI
    description: Option<String>,
    /// name of the executable (default: repo without the -cli suffix)
    #[arg(long)]
    binary: Option<String>,
    /// display name for config/app.php (default: derived from the binary)
    #[arg(long)]
    app_name: Option<String>,
    /// target directory (default: ./<repo> under cwd)
    #[arg(long)]
    path: Option<String>,
    /// defaults to `git config user.name`
    #[arg(long)]
    author: Option<String>,
    /// defaults to `git config user.email`
    #[arg(long)]
    email: Option<String>,
    /// skip git init/commit
    #[arg(long)]
    no_git: bool,
    /// print planned actions, write nothing
    #[arg(long)]
    dry_run: bool,
}

/// Output path => template, in the order the PHP version writes them.
/// `{{binary}}` as a path is the executable stub.
const FILES: &[(&str, &str)] = &[
    ("{{binary}}", include_str!("../stubs/binary")),
    ("composer.json", include_str!("../stubs/composer.json")),
    (
        "bootstrap/app.php",
        include_str!("../stubs/bootstrap/app.php"),
    ),
    (
        "bootstrap/providers.php",
        include_str!("../stubs/bootstrap/providers.php"),
    ),
    ("config/app.php", include_str!("../stubs/config/app.php")),
    (
        "config/commands.php",
        include_str!("../stubs/config/commands.php"),
    ),
    (
        "app/Providers/AppServiceProvider.php",
        include_str!("../stubs/app/Providers/AppServiceProvider.php"),
    ),
    (
        "app/Commands/SelfUpdateCommand.php",
        include_str!("../stubs/app/Commands/SelfUpdateCommand.php"),
    ),
    (
        "app/Commands/ExampleCommand.php",
        include_str!("../stubs/app/Commands/ExampleCommand.php"),
    ),
    ("box.json", include_str!("../stubs/box.json")),
    ("cliff.toml", include_str!("../stubs/cliff.toml")),
    ("version.txt", include_str!("../stubs/version.txt")),
    (
        "phpstan.neon.dist",
        include_str!("../stubs/phpstan.neon.dist"),
    ),
    (
        "phpunit.xml.dist",
        include_str!("../stubs/phpunit.xml.dist"),
    ),
    (
        "tests/TestCase.php",
        include_str!("../stubs/tests/TestCase.php"),
    ),
    ("tests/Pest.php", include_str!("../stubs/tests/Pest.php")),
    (
        "tests/Feature/ExampleCommandTest.php",
        include_str!("../stubs/tests/Feature/ExampleCommandTest.php"),
    ),
    (".editorconfig", include_str!("../stubs/editorconfig")),
    (".gitattributes", include_str!("../stubs/gitattributes")),
    (".gitignore", include_str!("../stubs/gitignore")),
    ("LICENSE", include_str!("../stubs/LICENSE")),
    ("CHANGELOG.md", include_str!("../stubs/CHANGELOG.md")),
    ("README.md", include_str!("../stubs/README.md")),
    (
        ".github/workflows/release.yml",
        include_str!("../stubs/github/workflows/release.yml"),
    ),
    (
        ".github/workflows/run-tests.yml",
        include_str!("../stubs/github/workflows/run-tests.yml"),
    ),
    (
        ".github/workflows/phpstan.yml",
        include_str!("../stubs/github/workflows/phpstan.yml"),
    ),
    (
        ".github/workflows/fix-php-code-style-issues.yml",
        include_str!("../stubs/github/workflows/fix-php-code-style-issues.yml"),
    ),
    (
        ".github/dependabot.yml",
        include_str!("../stubs/github/dependabot.yml"),
    ),
    (
        ".github/SECURITY.md",
        include_str!("../stubs/github/SECURITY.md"),
    ),
];

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            // Like Symfony Console: usage errors exit 1, help/version exit 0.
            return ExitCode::from(u8::from(e.use_stderr()));
        }
    };
    let out = Out::new();
    let ok = match cli.command {
        None => {
            let _ = Cli::command().print_help();
            true
        }
        Some(Command::Create(args)) => match create(&out, &args) {
            Ok(ok) => ok,
            Err(e) => {
                out.error(&e);
                false
            }
        },
        Some(Command::SelfUpdate { check }) => self_update(&out, check),
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// PHP truthiness of a string: "" and "0" are false.
fn truthy(s: &str) -> bool {
    !s.is_empty() && s != "0"
}

/// `$a ?: $b` for optional string options.
fn or(value: Option<&str>, fallback: impl FnOnce() -> String) -> String {
    match value {
        Some(v) if truthy(v) => v.to_string(),
        _ => fallback(),
    }
}

/// PHP's `trim()`: only " \t\n\r\0\x0B".
fn php_trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// `Scaffold::studly()`: ucwords over `-`/`_`/space-separated words, separators removed.
fn studly(value: &str) -> String {
    let spaced = value.replace(['-', '_'], " ");
    let mut upper = true;
    let mut out = String::with_capacity(spaced.len());
    for c in spaced.chars() {
        out.push(if upper { c.to_ascii_uppercase() } else { c });
        upper = matches!(c, ' ' | '\t' | '\r' | '\n' | '\x0C' | '\x0B');
    }
    out.replace(['-', '_', ' '], "")
}

/// `Str::beforeLast($value, '-cli')`: the whole value when the suffix is absent.
fn before_last_cli(value: &str) -> &str {
    value.rfind("-cli").map_or(value, |i| &value[..i])
}

/// `strtr($template, $replacements)` with `{{key}}` keys: one pass, so values
/// are never re-expanded, and GitHub Actions' `${{ }}` survive untouched.
fn render(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(i) = rest.find("{{") {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        match vars
            .iter()
            .find(|(k, _)| rest[2..].starts_with(k) && rest[2 + k.len()..].starts_with("}}"))
        {
            Some((k, v)) => {
                out.push_str(v);
                rest = &rest[k.len() + 4..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Current year in UTC (PHP's `date('Y')` with the default timezone).
fn year() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    // Howard Hinnant's civil_from_days.
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    yoe + era * 400 + i64::from(mp >= 10)
}

fn git_config(key: &str) -> String {
    std::process::Command::new("git")
        .args(["config", "--get", key])
        .output()
        .map(|o| php_trim(&String::from_utf8_lossy(&o.stdout)).to_string())
        .unwrap_or_default()
}

fn create(out: &Out, args: &CreateArgs) -> Result<bool, String> {
    let Some((vendor, repo)) = args.vendor_repo.split_once('/') else {
        out.error(&format!("Expected vendor/repo, got: {}", args.vendor_repo));
        return Ok(false);
    };
    let description = args.description.as_deref().unwrap_or("");
    let dry_run = args.dry_run;

    // Repo `deps-cli` installs a `deps` executable: the suffix names the
    // project, not the command people type.
    let binary = or(args.binary.as_deref(), || before_last_cli(repo).to_string());
    if binary.is_empty() {
        out.error("Could not derive a binary name; pass --binary=NAME");
        return Ok(false);
    }
    let app_name = or(args.app_name.as_deref(), || {
        format!("{} CLI", studly(&binary))
    });
    let temp_prefix = format!("{}_", binary.to_ascii_lowercase().replace('-', "_"));

    let author = or(args.author.as_deref(), || {
        let git = git_config("user.name");
        if truthy(&git) {
            git
        } else {
            "Jefferson Gonçalves".into()
        }
    });
    let email = or(args.email.as_deref(), || git_config("user.email"));
    let year = year().to_string();

    let dir = or(args.path.as_deref(), || {
        let cwd = std::env::current_dir().unwrap_or_default();
        format!("{}{}{repo}", cwd.display(), std::path::MAIN_SEPARATOR)
    });

    if !dry_run {
        for d in [
            "app/Commands",
            "app/Providers",
            "bootstrap",
            "config",
            "tests/Feature",
            "tests/Unit",
            ".github/workflows",
        ] {
            let path = format!("{dir}/{d}");
            std::fs::create_dir_all(&path).map_err(|e| format!("{path}: {e}"))?;
        }
    }

    let vars = [
        ("vendor", vendor),
        ("repo", repo),
        ("binary", binary.as_str()),
        ("appName", app_name.as_str()),
        ("description", description),
        ("tempPrefix", temp_prefix.as_str()),
        ("author", author.as_str()),
        ("email", email.as_str()),
        ("year", year.as_str()),
    ];

    let mut files: Vec<String> = Vec::new();
    for (relative, template) in FILES {
        let relative = render(relative, &vars);
        let path = format!("{dir}/{relative}");
        if Path::new(&path).exists() {
            files.push(format!("skip (exists) {relative}"));
            continue;
        }
        if dry_run {
            files.push(format!("write (dry-run) {relative}"));
            continue;
        }
        if let Some(parent) = Path::new(&path).parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{path}: {e}"))?;
        }
        // ponytail: every stub is rendered; only the PHP-rendered ones carry {{key}} placeholders.
        std::fs::write(&path, render(template, &vars)).map_err(|e| format!("{path}: {e}"))?;
        files.push(format!("write {relative}"));
    }

    let mut git_log = Vec::new();
    if !args.no_git {
        for (cmd, argv) in [
            ("init -q", &["init", "-q"][..]),
            ("checkout -q -B main", &["checkout", "-q", "-B", "main"]),
            ("add .", &["add", "."]),
            (
                "commit -q -m \"chore: scaffold Laravel Zero CLI project\"",
                &[
                    "commit",
                    "-q",
                    "-m",
                    "chore: scaffold Laravel Zero CLI project",
                ],
            ),
        ] {
            git_log.push(git(&dir, cmd, argv, dry_run)?);
        }
    }

    out.info(&format!(
        "{}Scaffolded {vendor}/{repo} at {dir} (binary: {binary})",
        if dry_run { "[dry-run] " } else { "" }
    ));
    for line in &files {
        println!("  {line}");
    }
    if !args.no_git {
        println!("  git: {}", git_log.join(" | "));
    }
    println!();
    out.info("Next steps:");
    for step in [
        "composer install".to_string(),
        "composer test".into(),
        format!("php {binary} example world"),
        format!("gh repo create {vendor}/{repo} --public --source={dir} --remote=origin --push"),
        "gh workflow run release.yml --ref main   # builds the PHAR, tags, and publishes".into(),
        format!("packagist submit https://github.com/{vendor}/{repo}"),
    ] {
        println!("  - {step}");
    }
    Ok(true)
}

fn git(dir: &str, cmd: &str, argv: &[&str], dry_run: bool) -> Result<String, String> {
    if dry_run {
        return Ok(format!("(dry-run) git {cmd}"));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    Ok(
        match std::process::Command::new("git")
            .args(argv)
            .current_dir(dir)
            .output()
        {
            Ok(o) if o.status.success() => format!("git {cmd} ok"),
            Ok(o) => format!(
                "git {cmd} FAILED: {}",
                php_trim(&String::from_utf8_lossy(&o.stderr))
            ),
            Err(e) => format!("git {cmd} FAILED: {e}"),
        },
    )
}

fn self_update(out: &Out, check: bool) -> bool {
    let current = env!("CARGO_PKG_VERSION");
    out.info(&format!("Current version: <comment>{current}</comment>"));

    let releases = match self_update::backends::github::Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name(BIN)
        .current_version(current)
        .build()
        .and_then(|u| u.get_latest_release())
    {
        Ok(r) => r,
        Err(e) => {
            out.error(&format!("Failed to fetch latest release from GitHub: {e}"));
            return false;
        }
    };
    let Some(release) = releases.latest() else {
        out.error("Invalid release data from GitHub.");
        return false;
    };
    let latest = release.version().trim_start_matches('v').to_string();

    if !self_update::version::bump_is_greater(current, &latest).unwrap_or(false) {
        out.info("You are already using the latest version.");
        return true;
    }
    out.info(&format!(
        "A new version is available: <comment>{latest}</comment>"
    ));
    if check {
        return true;
    }

    let target = self_update::get_target();
    let ext = if cfg!(windows) { "zip" } else { "tar.gz" };
    let asset_name = format!("{REPO_NAME}-{latest}-{target}.{ext}");
    let Some(asset) = release.assets().iter().find(|a| a.name() == asset_name) else {
        out.error(&format!(
            "Release asset {asset_name} not found in the latest release."
        ));
        return false;
    };

    let result = (|| -> Result<(), String> {
        let tmp = std::env::temp_dir().join(format!("laravel_zero_cli_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let archive = tmp.join(&asset_name);
        out.task("Downloading update", || {
            let mut file = std::fs::File::create(&archive).map_err(|e| e.to_string())?;
            self_update::Download::from_url(asset.download_url())
                .request_header("Accept", "application/octet-stream")
                .download_to(&mut file)
                .map_err(|e| format!("Failed to download the update: {e}"))
        })?;
        let bin = format!("{BIN}{}", std::env::consts::EXE_SUFFIX);
        let replaced = out.task("Replacing binary", || {
            self_update::Extract::from_source(&archive)
                .extract_file(&tmp, &bin)
                .map_err(|e| format!("Failed to extract the update: {e}"))?;
            self_replace::self_replace(tmp.join(&bin))
                .map_err(|e| format!("Failed to replace the binary: {e}"))
        });
        let _ = std::fs::remove_dir_all(&tmp);
        replaced
    })();

    if let Err(e) = result {
        out.error(&e);
        return false;
    }
    println!();
    out.info(&format!(
        "Successfully updated to <comment>{latest}</comment>."
    ));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studly_matches_php() {
        assert_eq!(studly("deps"), "Deps");
        assert_eq!(studly("My-Tool-cli-x"), "MyToolCliX");
        assert_eq!(studly("foo_bar baz"), "FooBarBaz");
        assert_eq!(studly(""), "");
    }

    #[test]
    fn binary_drops_the_last_cli_suffix() {
        assert_eq!(before_last_cli("deps-cli"), "deps");
        assert_eq!(before_last_cli("a-cli-b-cli"), "a-cli-b");
        assert_eq!(before_last_cli("tool"), "tool");
        assert_eq!(before_last_cli("-cli"), "");
    }

    #[test]
    fn render_is_single_pass_and_keeps_actions_expressions() {
        let vars = [("a", "{{b}}"), ("b", "B")];
        assert_eq!(
            render("{{a}}-{{b}}-{{c}}-${{ x }}-{{{b}}}", &vars),
            "{{b}}-B-{{c}}-${{ x }}-{B}"
        );
    }

    #[test]
    fn year_is_sane() {
        assert!(year() >= 2026);
    }
}
