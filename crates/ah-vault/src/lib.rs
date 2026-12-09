//! Vault safety utilities and personal vault workflows.

pub mod personal;
pub(crate) mod rollback;
pub mod share;

pub mod git;

use anyhow::Context;
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// Read-only view of a shared-home Git checkout. Remote refs are never refreshed here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedHomeStatus {
    pub branch: String,
    pub upstream: Option<String>,
    pub clean: bool,
    pub ahead: usize,
    pub behind: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullResult {
    pub old_head: String,
    pub new_head: String,
    pub upstream: String,
}

/// Inspect a shared-home checkout without fetching or changing any repository state.
pub fn shared_home_status(path: &Path) -> anyhow::Result<SharedHomeStatus> {
    let root = checkout_root(path)?;
    let branch = git_output(&root, &["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    let upstream = git_output_optional(
        &root,
        &[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            "@{upstream}",
        ],
    )?;
    let clean = git_output(
        &root,
        &["status", "--porcelain=v1", "--untracked-files=all"],
    )?
    .is_empty();
    let (ahead, behind) = if upstream.is_some() {
        let counts = git_output(
            &root,
            &["rev-list", "--left-right", "--count", "HEAD...@{upstream}"],
        )?;
        let mut counts = counts.split_whitespace();
        let ahead = counts
            .next()
            .context("Git returned no ahead count")?
            .parse()?;
        let behind = counts
            .next()
            .context("Git returned no behind count")?
            .parse()?;
        (ahead, behind)
    } else {
        (0, 0)
    };
    Ok(SharedHomeStatus {
        branch,
        upstream,
        clean,
        ahead,
        behind,
    })
}

/// Fetch the configured upstream and fast-forward only a clean local branch.
/// Local changes and divergent histories are preserved and reported, never merged.
pub fn pull_shared_home(path: &Path) -> anyhow::Result<PullResult> {
    let root = checkout_root(path)?;
    // Pull bypasses the checked Git runner below; validate storage before even fetching.
    crate::git::validate_mutation_repository(&root)?;
    let initial = shared_home_status(&root)?;
    if !initial.clean {
        anyhow::bail!(
            "shared home has uncommitted changes; commit or preserve them before pulling"
        );
    }
    let upstream = initial
        .upstream
        .context("shared-home branch has no configured upstream")?;
    let (remote, branch) = upstream
        .split_once('/')
        .context("configured upstream must have the form remote/branch")?;
    if remote == "." || remote.is_empty() || branch.is_empty() {
        anyhow::bail!("configured upstream must name a remote branch");
    }
    let remote_ref = format!("refs/remotes/{upstream}");
    let source_ref = format!("refs/heads/{branch}");
    let refspec = format!("+{source_ref}:{remote_ref}");
    git_output(&root, &["check-ref-format", &source_ref])?;
    let old_head = git_output(&root, &["rev-parse", "HEAD"])?;
    let old_remote_ref = git_output_optional(&root, &["rev-parse", "--verify", &remote_ref])?;
    if let Some(old_remote_ref) = old_remote_ref.as_deref() {
        let remote_relation = crate::git::command(
            &root,
            &[
                "merge-base",
                "--is-ancestor",
                old_remote_ref,
                old_head.as_str(),
            ],
            true,
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("starting git merge-base")?;
        if !remote_relation.success() {
            anyhow::bail!(
                "local branch has diverged from or rewound its recorded upstream; refusing pull"
            );
        }
    }
    git_output(&root, &["fetch", "--no-tags", remote, &refspec])?;
    let fetched_ref = git_output(&root, &["rev-parse", "--verify", &remote_ref])?;
    if let Some(old_remote_ref) = old_remote_ref.as_deref() {
        if old_remote_ref != fetched_ref {
            let remote_advance = crate::git::command(
                &root,
                &[
                    "merge-base",
                    "--is-ancestor",
                    old_remote_ref,
                    fetched_ref.as_str(),
                ],
                true,
            )
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("starting git merge-base")?;
            if !remote_advance.success() {
                anyhow::bail!("shared-home upstream was rewound or diverged; refusing pull");
            }
        }
    }
    let current_head = git_output(&root, &["rev-parse", "HEAD"])?;
    if current_head != old_head {
        anyhow::bail!("shared-home HEAD changed while fetching; refusing to pull");
    }
    let still_clean = git_output(
        &root,
        &["status", "--porcelain=v1", "--untracked-files=all"],
    )?
    .is_empty();
    if !still_clean {
        anyhow::bail!("shared home changed while fetching; refusing to pull");
    }
    let current_upstream = git_output_optional(
        &root,
        &[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            "@{upstream}",
        ],
    )?;
    if current_upstream.as_deref() != Some(upstream.as_str()) {
        anyhow::bail!("shared-home upstream changed while fetching; refusing to pull");
    }
    if old_remote_ref.is_some() {
        let ancestry = crate::git::command(
            &root,
            &["merge-base", "--is-ancestor", "HEAD", remote_ref.as_str()],
            true,
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("starting git merge-base")?;
        if !ancestry.success() {
            anyhow::bail!(
                "shared-home history is divergent or cannot be verified; refusing non-fast-forward pull"
            );
        }
    }
    let still_clean = git_output(
        &root,
        &["status", "--porcelain=v1", "--untracked-files=all"],
    )?
    .is_empty();
    if !still_clean {
        anyhow::bail!("shared home changed before fast-forward; refusing to pull");
    }
    let final_head = git_output(&root, &["rev-parse", "HEAD"])?;
    if final_head != old_head {
        anyhow::bail!("shared-home HEAD changed before fast-forward; refusing to pull");
    }
    git_output(&root, &["merge", "--ff-only", remote_ref.as_str()])?;
    let new_head = git_output(&root, &["rev-parse", "HEAD"])?;
    Ok(PullResult {
        old_head,
        new_head,
        upstream,
    })
}

fn checkout_root(path: &Path) -> anyhow::Result<PathBuf> {
    let root = path
        .canonicalize()
        .with_context(|| format!("shared-home path does not exist: {}", path.display()))?;
    let top = git_output(&root, &["rev-parse", "--show-toplevel"])?;
    let top = PathBuf::from(top).canonicalize()?;
    if root != top {
        anyhow::bail!(
            "shared-home path must be the Git checkout root: {}",
            root.display()
        );
    }
    Ok(root)
}

fn git_output(path: &Path, args: &[&str]) -> anyhow::Result<String> {
    let output = crate::git::command(path, args, true)
        .output()
        .with_context(|| {
            format!(
                "starting git {}",
                args.first().copied().unwrap_or("command")
            )
        })?;
    if !output.status.success() {
        let diagnostic = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        anyhow::bail!(
            "git {} failed{}",
            args.first().copied().unwrap_or("command"),
            if diagnostic.is_empty() {
                String::new()
            } else {
                format!(": {diagnostic}")
            }
        );
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn git_output_optional(path: &Path, args: &[&str]) -> anyhow::Result<Option<String>> {
    let output = crate::git::command(path, args, true)
        .output()
        .with_context(|| {
            format!(
                "starting git {}",
                args.first().copied().unwrap_or("command")
            )
        })?;
    if output.status.success() {
        Ok(Some(String::from_utf8(output.stdout)?.trim().to_owned()))
    } else {
        Ok(None)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretFinding {
    pub path: std::path::PathBuf,
    pub line: usize,
}

/// One `Standards/*.md` file, mirrored into opted-in repositories by `vesica sync-standards`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standard {
    /// File stem, e.g. `coding-standards` from `Standards/coding-standards.md`.
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Files under `Standards/` that `sync-standards` mirrors, ordered by name.
pub fn standards(shared: &std::path::Path) -> anyhow::Result<Vec<Standard>> {
    let dir = shared.join("Standards");
    if !dir.is_dir() {
        anyhow::bail!("no Standards/ directory in {}", shared.display());
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        let is_markdown = path.is_file() && path.extension().is_some_and(|e| e == "md");
        if !is_markdown {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        files.push(Standard {
            name: name.to_owned(),
            bytes: std::fs::read(&path)?,
        });
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(files)
}

/// Outcome of [`new_skill`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillScaffold {
    /// Path relative to the shared home.
    pub path: String,
    pub branch: Option<String>,
    pub committed: bool,
}

/// Scaffold a skill in the shared home on a branch (plan §5.4). A person runs this, edits the
/// scaffold and opens the PR: nothing is ever pushed, and the current branch is never written to.
pub fn new_skill(
    shared: &std::path::Path,
    name: &str,
    description: Option<&str>,
    dry_run: bool,
) -> anyhow::Result<SkillScaffold> {
    validate_skill_name(name)?;
    if !shared.is_dir() || !shared.join("Agents").is_dir() {
        anyhow::bail!(
            "{} is not a shared home (no Agents/ directory)",
            shared.display()
        );
    }
    let relative = format!("Agents/Skills/{name}/SKILL.md");
    let path = shared.join(&relative);
    if path.exists() || shared.join("Agents/Skills").join(name).exists() {
        anyhow::bail!("skill {name} already exists ({relative})");
    }
    let branch = format!("skill/{name}");
    let body = skill_scaffold(name, description);
    if !git::is_repository(shared) {
        if !dry_run {
            std::fs::create_dir_all(path.parent().unwrap_or(shared))?;
            std::fs::write(&path, body)?;
        }
        return Ok(SkillScaffold {
            path: relative,
            branch: None,
            committed: false,
        });
    }
    if !git::isolated(shared, &["status", "--porcelain"])?.is_empty() {
        anyhow::bail!(
            "{} has uncommitted changes; commit or stash them before scaffolding a skill",
            shared.display()
        );
    }
    let branches = git::isolated(shared, &["branch", "--list", &branch])?;
    if !branches.trim().is_empty() {
        anyhow::bail!("branch {branch} already exists");
    }
    if !git::isolated(shared, &["ls-files", "--", &relative])?.is_empty() {
        anyhow::bail!("skill {name} already exists ({relative})");
    }
    if dry_run {
        return Ok(SkillScaffold {
            path: relative,
            branch: Some(branch),
            committed: false,
        });
    }
    git::isolated(shared, &["checkout", "-q", "-b", &branch])?;
    let written = (|| -> anyhow::Result<()> {
        std::fs::create_dir_all(path.parent().unwrap_or(shared))?;
        rollback::note_created(&path);
        std::fs::write(&path, body)?;
        git::isolated(shared, &["add", "--", &relative])?;
        git::user(
            shared,
            &["commit", "-q", "-m", &format!("Add {name} skill")],
        )?;
        Ok(())
    })();
    if written.is_err() {
        // Leave the checkout exactly as it was found: no branch, no staged change and no
        // untracked scaffold file (`git checkout -f` alone leaves untracked files behind).
        let _ = git::isolated(shared, &["reset", "-q"]);
        rollback::remove_created(shared, &path);
        let _ = git::isolated(shared, &["checkout", "-q", "-f", "-"]);
        let _ = git::isolated(shared, &["branch", "-D", &branch]);
    }
    written?;
    Ok(SkillScaffold {
        path: relative,
        branch: Some(branch),
        committed: true,
    })
}

/// Skill names mirror folder names: lowercase, digits, `-` and `_`, at most 64 characters.
fn validate_skill_name(name: &str) -> anyhow::Result<()> {
    let safe = !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
        && !name.starts_with(['-', '.'])
        && !name.ends_with('-');
    if !safe {
        anyhow::bail!(
            "skill name must be 1-64 lowercase ASCII letters, digits, '-' or '_', not starting with '-' or '.' and not ending with '-'"
        );
    }
    Ok(())
}

/// The scaffold skill-lint accepts: a name matching the folder and a non-empty description.
fn skill_scaffold(name: &str, description: Option<&str>) -> String {
    let placeholder =
        "TODO: describe when to use this skill, in one line starting with: Use when ...";
    let description = description
        .unwrap_or(placeholder)
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!(
        "---\nname: {name}\ndescription: \"{description}\"\n---\n\n# {name}\n\n## When to use\n\n## How\n\n## Notes\n"
    )
}

/// A stable, secret-safe lint diagnostic. `message` contains rule-specific prose only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintFinding {
    pub path: std::path::PathBuf,
    pub line: usize,
    pub rule: &'static str,
    pub message: &'static str,
}

/// Check shared-home structure and Markdown links without including document text.
pub fn lint_shared_home(root: &std::path::Path) -> anyhow::Result<Vec<LintFinding>> {
    use walkdir::WalkDir;

    if !root.is_dir() {
        anyhow::bail!("shared-home root is not a directory");
    }
    // Link containment compares canonical candidates, so normalize the selected root too.
    let canonical_root = root.canonicalize()?;
    let root = canonical_root.as_path();
    let mut findings = Vec::new();
    let mut files = Vec::new();
    let mut directories = Vec::new();
    // `.git/` is repository metadata, not shared-home content (pack files routinely exceed 1 MB).
    let walker = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !(e.depth() == 1 && e.file_name() == ".git"));
    let lfs = LfsRules::load(root)?;
    for entry in walker {
        let entry = entry?;
        let relative = entry.path().strip_prefix(root)?.to_path_buf();
        if entry.file_type().is_symlink() {
            continue;
        }
        if entry.file_type().is_dir() {
            directories.push(relative);
        } else if entry.file_type().is_file() {
            files.push((
                relative,
                entry.path().to_path_buf(),
                entry.metadata()?.len(),
            ));
        }
    }
    for directory in &directories {
        let mut components = directory.components();
        let area = components
            .next()
            .and_then(|c| c.as_os_str().to_str())
            .is_some_and(|p| matches!(p, "Knowledge" | "Decisions" | "Templates"));
        if !area || components.next().is_none() {
            continue;
        }
        if !files.iter().any(|(p, _, _)| {
            p.parent() == Some(directory.as_path())
                && p.file_name().is_some_and(|n| n == "README.md")
        }) {
            findings.push(LintFinding {
                path: directory.clone(),
                line: 0,
                rule: "VSH001",
                message: "directory is missing README.md",
            });
        }
    }
    for (relative, full, size) in &files {
        let rel = relative.to_string_lossy().replace('\\', "/");
        let lfs_tracked = lfs.tracks(&rel);
        let d28_binary = relative
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| D28_BINARY_TYPES.contains(&e.to_ascii_lowercase().as_str()));
        if d28_binary && !lfs_tracked {
            findings.push(LintFinding {
                path: relative.clone(),
                line: 0,
                rule: "VSH012",
                message:
                    "binary file type must be tracked with Git LFS (.gitattributes filter=lfs)",
            });
        }
        if relative.file_name().is_some_and(|n| n == "SKILL.md")
            && relative
                .components()
                .next()
                .is_some_and(|c| c.as_os_str() == "Agents" || c.as_os_str() == "Standards")
        {
            if let Ok(text) = std::fs::read_to_string(full) {
                findings.extend(lint_skill(relative, &text));
            }
        }
        // D28: the 1 MB cap applies to files not stored in Git LFS.
        if *size > 1_000_000 && !lfs_tracked {
            findings.push(LintFinding {
                path: relative.clone(),
                line: 0,
                rule: "VSH002",
                message: "file exceeds the 1 MB shared-home size limit",
            });
            continue;
        }
        if rel.starts_with(".git/")
            || rel.starts_with(".obsidian/")
            || relative.extension().is_none_or(|e| e != "md")
        {
            continue;
        }
        let bytes = std::fs::read(full)?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        if is_policy_markdown(relative) {
            findings.extend(lint_frontmatter(relative, text));
        }
        for (i, line) in text.lines().enumerate() {
            let line_no = i + 1;
            let lower = line.to_ascii_lowercase();
            if line.contains("/mnt/")
                || line.contains("/home/")
                || lower.contains("c:/users/")
                || lower.contains("\\\\users\\\\")
            {
                findings.push(LintFinding {
                    path: relative.clone(),
                    line: line_no,
                    rule: "VSH003",
                    message: "personal filesystem path found",
                });
            }
            if email_address_pattern()
                .find_iter(line)
                .any(|m| valid_email_match(line, m.start(), m.end()))
            {
                findings.push(LintFinding {
                    path: relative.clone(),
                    line: line_no,
                    rule: "VSH007",
                    message: "email address found",
                });
            }
            let mut rest = line;
            while let Some(start) = rest.find("[[") {
                let after = &rest[start + 2..];
                let Some(end) = after.find("]]") else {
                    break;
                };
                let target = after[..end]
                    .split('|')
                    .next()
                    .unwrap_or("")
                    .split('#')
                    .next()
                    .unwrap_or("")
                    .trim();
                if !target.is_empty() {
                    let resolves = share::resolve_shared_target(root, relative, target).is_some();
                    if !resolves {
                        findings.push(LintFinding {
                            path: relative.clone(),
                            line: line_no,
                            rule: "VSH004",
                            message: "wikilink target does not resolve within the shared home",
                        });
                    }
                }
                rest = &after[end + 2..];
            }
        }
    }
    for finding in scan_secrets(root)? {
        if let Ok(relative) = finding.path.strip_prefix(root) {
            findings.push(LintFinding {
                path: relative.to_path_buf(),
                line: finding.line,
                rule: "VSH006",
                message: "potential credential pattern detected",
            });
        }
    }
    findings.sort_by(|a, b| {
        a.path
            .cmp(&b.path)
            .then(a.line.cmp(&b.line))
            .then(a.rule.cmp(b.rule))
    });
    Ok(findings)
}

/// File types that must live in Git LFS in the shared home (D28).
const D28_BINARY_TYPES: &[&str] = &["svg", "png", "jpg", "jpeg", "pdf"];

/// `filter` rules from the root `.gitattributes`, applied as Git does: the last matching line
/// that sets or unsets `filter` wins. Supports `*`, `?`, `**`, anchored and basename patterns.
struct LfsRules(Vec<(regex::Regex, bool)>);

impl LfsRules {
    fn load(root: &std::path::Path) -> anyhow::Result<Self> {
        let text = match std::fs::read_to_string(root.join(".gitattributes")) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error.into()),
        };
        let mut rules = Vec::new();
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            let Some(pattern) = fields.next() else {
                continue;
            };
            if pattern.starts_with('#') {
                continue;
            }
            let mut setting = None;
            for attr in fields {
                if attr == "filter=lfs" {
                    setting = Some(true);
                } else if attr.starts_with("filter=") || attr == "-filter" || attr == "!filter" {
                    setting = Some(false);
                }
            }
            if let Some(lfs) = setting {
                rules.push((glob_regex(pattern)?, lfs));
            }
        }
        Ok(Self(rules))
    }

    fn tracks(&self, path: &str) -> bool {
        self.0
            .iter()
            .rev()
            .find(|(pattern, _)| pattern.is_match(path))
            .is_some_and(|(_, lfs)| *lfs)
    }
}

fn glob_regex(pattern: &str) -> anyhow::Result<regex::Regex> {
    let anchored = pattern.trim_start_matches('/');
    // Without a slash (other than a leading one), Git matches the pattern against the basename.
    let prefix = if pattern.contains('/') {
        "^"
    } else {
        "^(?:.*/)?"
    };
    let mut out = String::from(prefix);
    let chars: Vec<char> = anchored.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' if chars.get(i + 1) == Some(&'*') => {
                if chars.get(i + 2) == Some(&'/') {
                    out.push_str("(?:.*/)?");
                    i += 3;
                } else {
                    out.push_str(".*");
                    i += 2;
                }
                continue;
            }
            '*' => out.push_str("[^/]*"),
            '?' => out.push_str("[^/]"),
            c => out.push_str(&regex::escape(&c.to_string())),
        }
        i += 1;
    }
    out.push('$');
    Ok(regex::Regex::new(&out)?)
}

/// skill-lint (plan §5.5) for `SKILL.md` under `Agents/` and `Standards/`.
fn lint_skill(path: &std::path::Path, text: &str) -> Vec<LintFinding> {
    use yaml_rust2::Yaml;
    let finding = |rule, message| LintFinding {
        path: path.to_path_buf(),
        line: 1,
        rule,
        message,
    };
    let mut lines = text.lines();
    let mut yaml = Vec::new();
    let mut closed = false;
    if lines.next().map(str::trim_end) == Some("---") {
        for line in lines {
            if line.trim_end() == "---" {
                closed = true;
                break;
            }
            yaml.push(line);
        }
    }
    let mapping = closed
        .then(|| yaml_rust2::YamlLoader::load_from_str(&yaml.join("\n")).ok())
        .flatten()
        .and_then(|docs| docs.into_iter().next());
    let Some(Yaml::Hash(map)) = mapping else {
        return vec![finding("VSH013", "skill frontmatter is missing or invalid")];
    };
    let text_field = |name: &str| match map.get(&Yaml::String(name.to_owned())) {
        Some(Yaml::String(value)) if !value.trim().is_empty() => Some(value.trim().to_owned()),
        _ => None,
    };
    let mut findings = Vec::new();
    let folder = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str());
    if text_field("name").as_deref() != folder {
        findings.push(finding("VSH014", "skill name must match its folder name"));
    }
    if text_field("description").is_none() {
        findings.push(finding("VSH015", "skill description is missing"));
    }
    findings
}

fn is_policy_markdown(path: &std::path::Path) -> bool {
    path.components()
        .next()
        .and_then(|component| component.as_os_str().to_str())
        .is_some_and(|area| matches!(area, "Knowledge" | "Decisions" | "Templates"))
}

fn lint_frontmatter(path: &std::path::Path, text: &str) -> Vec<LintFinding> {
    let mut findings = Vec::new();
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        let is_area_index = path.file_name().is_some_and(|name| name == "README.md")
            && path
                .parent()
                .is_some_and(|parent| parent.components().count() == 1);
        if !is_area_index {
            findings.push(LintFinding {
                path: path.to_path_buf(),
                line: 1,
                rule: "VSH009",
                message: "required YAML frontmatter is missing",
            });
        }
        return findings;
    }
    let mut yaml_lines = Vec::new();
    let mut closed = false;
    for line in lines {
        if line == "---" {
            closed = true;
            break;
        }
        yaml_lines.push(line);
    }
    if !closed {
        findings.push(LintFinding {
            path: path.to_path_buf(),
            line: 1,
            rule: "VSH008",
            message: "YAML frontmatter is not closed",
        });
        return findings;
    }
    let yaml = yaml_lines.join("\n");
    // Templates may use unquoted date placeholders that are not valid YAML scalars.
    let parse_yaml = yaml
        .lines()
        .map(|line| {
            if let Some((key, value)) = line.split_once(':') {
                let value = value.trim();
                if value.starts_with("{{") && value.ends_with("}}") {
                    return format!("{key}: \"{value}\"");
                }
            }
            line.to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n");
    use yaml_rust2::Yaml;
    let value = match yaml_rust2::YamlLoader::load_from_str(&parse_yaml) {
        Ok(documents) => documents.into_iter().next().unwrap_or(Yaml::Null),
        Err(error) => {
            findings.push(LintFinding {
                path: path.to_path_buf(),
                // Marker lines are 1-based within the frontmatter; the file adds the `---` line.
                line: error.marker().line() + 1,
                rule: "VSH008",
                message: "YAML frontmatter is invalid",
            });
            return findings;
        }
    };
    let Yaml::Hash(mapping) = &value else {
        findings.push(LintFinding {
            path: path.to_path_buf(),
            line: 2,
            rule: "VSH008",
            message: "YAML frontmatter must be a mapping",
        });
        return findings;
    };
    let field = |name: &str| mapping.get(&Yaml::String(name.to_owned()));
    let is_template = path
        .components()
        .next()
        .is_some_and(|c| c.as_os_str() == "Templates");
    for name in [
        "title",
        "created",
        "updated",
        "type",
        "area",
        "tags",
        "owner",
        "authority",
    ]
    .into_iter()
    .filter(|name| !is_template || !matches!(*name, "owner" | "authority"))
    {
        let value = field(name);
        let valid_shape = match name {
            "title" | "created" | "updated" | "type" | "area" | "owner" | "authority" => {
                value.is_some_and(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
            }
            "tags" => value.is_some_and(|v| matches!(v, Yaml::Array(_))),
            _ => true,
        };
        if !valid_shape {
            findings.push(LintFinding {
                path: path.to_path_buf(),
                line: 1,
                rule: "VSH009",
                message: "required frontmatter field is missing or invalid",
            });
            break;
        }
    }
    if is_template {
        return findings;
    }
    if let Some(authority) = field("authority").and_then(Yaml::as_str) {
        if !matches!(authority, "working" | "mirror" | "digest") {
            findings.push(LintFinding {
                path: path.to_path_buf(),
                line: 1,
                rule: "VSH010",
                message: "frontmatter authority must be working, mirror, or digest",
            });
        } else if matches!(authority, "mirror" | "digest")
            && field("source").is_none_or(Yaml::is_null)
        {
            findings.push(LintFinding {
                path: path.to_path_buf(),
                line: 1,
                rule: "VSH011",
                message: "mirror and digest notes require a source field",
            });
        }
    }
    findings
}

fn valid_email_match(line: &str, start: usize, end: usize) -> bool {
    let candidate = &line[start..end];
    let Some((local, domain)) = candidate.rsplit_once('@') else {
        return false;
    };
    let local = local.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
    let Some((_, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    !local.is_empty()
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && domain
            .split('.')
            .all(|label| !label.is_empty() && !label.starts_with('-') && !label.ends_with('-'))
        && tld.chars().all(|c| c.is_ascii_alphabetic())
        && !line[end..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '.')
}

fn email_address_pattern() -> &'static regex::Regex {
    static EMAIL: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    EMAIL.get_or_init(|| {
        regex::Regex::new(r"(?i)(?:^|[^\w.+-])[a-z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,63}")
            .expect("the email-address pattern is a compile-time constant")
    })
}

/// Scan text files for common high-confidence credential patterns. Findings omit matched text.
fn secret_patterns() -> &'static [regex::Regex] {
    static PATTERNS: std::sync::OnceLock<Vec<regex::Regex>> = std::sync::OnceLock::new();
    PATTERNS.get_or_init(|| {
        [
            r"\bgh[pousr]_[A-Za-z0-9]{30,}\b",
            r"\bgithub_pat_[A-Za-z0-9_]{30,}\b",
            r"\bsk-[A-Za-z0-9_-]{24,}\b",
            r"\b(AKIA|ASIA)[A-Z0-9]{16}\b",
            r"-----BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY-----",
        ]
        .iter()
        .map(|p| regex::Regex::new(p).expect("valid secret pattern"))
        .collect()
    })
}

fn credential_assignment_pattern() -> &'static regex::Regex {
    static PATTERN: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    PATTERN.get_or_init(|| {
        regex::Regex::new(
            r"(?i)\b(password|client_secret|api_key)\s*[:=]\s*([^\s#;]{8,}|kv_get\s*\()",
        )
        .expect("valid credential assignment pattern")
    })
}

/// Ignore Key Vault lookups; a retrieval expression is not itself a credential value.
/// Keep literal assignments and all independent high-confidence secret patterns covered.
fn is_secret_line(line: &str) -> bool {
    secret_patterns()
        .iter()
        .any(|pattern| pattern.is_match(line))
        || credential_assignment_pattern()
            .captures_iter(line)
            .any(|captures| {
                let value = &line[captures.get(2).expect("pattern captures its value").start()..];
                !is_key_vault_lookup(value)
            })
}

fn is_key_vault_lookup(value: &str) -> bool {
    let Some(arguments) = value.strip_prefix("kv_get") else {
        return false;
    };
    let arguments = arguments.trim_start();
    if !arguments.starts_with('(') {
        return false;
    }
    let mut depth = 0usize;
    let mut quote = None;
    let mut escaped = false;
    for (index, ch) in arguments.char_indices() {
        if let Some(delimiter) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == delimiter {
                quote = None;
            }
        } else {
            match ch {
                '\'' | '"' => quote = Some(ch),
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        let rest = arguments[index + 1..].trim_start();
                        return rest.is_empty() || rest.starts_with(['#', ';']);
                    }
                }
                _ => {}
            }
        }
    }
    false
}

/// Result of scanning one candidate without conflating clean and unscanned files.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ScanOutcome {
    ScannedClean,
    Findings(Vec<usize>),
    UnsupportedOrBinary,
    ExcludedAsset,
    Oversized,
    Error(std::io::ErrorKind),
}

const MAX_SCAN_BYTES: u64 = 2_000_000;

/// Scan one bounded candidate while preserving distinct outcomes for mutation gates.
fn scan_file_outcome(path: &std::path::Path) -> ScanOutcome {
    let metadata = match std::fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => return ScanOutcome::Error(error.kind()),
    };
    if metadata.len() > MAX_SCAN_BYTES {
        return ScanOutcome::Oversized;
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => return ScanOutcome::Error(error.kind()),
    };
    // Binary assets are an explicit exemption, not a scanned-clean result. This bounded
    // heuristic does not inspect images/PDFs; LFS policy is independently enforced by lint.
    let unsupported = bytes.contains(&0) || std::str::from_utf8(&bytes).is_err();
    if unsupported {
        let asset = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| {
                ["png", "jpg", "jpeg", "gif", "webp", "pdf"]
                    .contains(&ext.to_ascii_lowercase().as_str())
            });
        return if asset {
            ScanOutcome::ExcludedAsset
        } else {
            ScanOutcome::UnsupportedOrBinary
        };
    }
    let text = std::str::from_utf8(&bytes).expect("UTF-8 checked above");
    let findings: Vec<_> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| is_secret_line(line))
        .map(|(index, _)| index + 1)
        .collect();
    if findings.is_empty() {
        ScanOutcome::ScannedClean
    } else {
        ScanOutcome::Findings(findings)
    }
}

/// 1-based line numbers of bounded UTF-8 files matching a secret pattern.
/// Oversized and unreadable candidates are errors so mutation gates fail closed.
pub(crate) fn scan_file(path: &std::path::Path) -> anyhow::Result<Vec<usize>> {
    match scan_file_outcome(path) {
        ScanOutcome::ScannedClean => Ok(Vec::new()),
        ScanOutcome::ExcludedAsset => {
            report_excluded_asset(path);
            Ok(Vec::new())
        }
        ScanOutcome::UnsupportedOrBinary => anyhow::bail!(
            "{} is unsupported/binary; refusing unscanned candidate (only image/PDF assets are exempt)",
            path.display()
        ),
        ScanOutcome::Findings(lines) => Ok(lines),
        ScanOutcome::Oversized => anyhow::bail!(
            "{} exceeds the {}-byte secret scan limit; refusing unscanned candidate",
            path.display(),
            MAX_SCAN_BYTES
        ),
        ScanOutcome::Error(kind) => {
            anyhow::bail!("cannot scan {} ({kind:?})", path.display())
        }
    }
}

pub struct ScanReport {
    pub findings: Vec<SecretFinding>,
    pub scanned_files: usize,
    pub excluded_assets: Vec<std::path::PathBuf>,
}

pub fn scan_secrets(root: &std::path::Path) -> anyhow::Result<Vec<SecretFinding>> {
    let report = scan_report(root)?;
    for asset in &report.excluded_assets {
        report_excluded_asset(asset);
    }
    Ok(report.findings)
}

fn report_excluded_asset(path: &std::path::Path) {
    eprintln!(
        "Excluded/unscanned asset: {} (image/PDF exemption; not counted as clean)",
        path.display()
    );
}

/// Scan a root without applying personal-vault exclusions. Shared-home and generic scans include
/// top-level `Team/`, preserving the existing `vault-scan` contract.
pub fn scan_report(root: &std::path::Path) -> anyhow::Result<ScanReport> {
    scan_report_with_team(root, true)
}

/// Scan a personal-vault root. Its top-level `Team/` entry is an external/shared home and is
/// never traversed; all personal candidates retain the usual fail-closed scan behavior.
pub fn scan_personal_vault_report(root: &std::path::Path) -> anyhow::Result<ScanReport> {
    scan_report_with_team(root, false)
}

fn scan_report_with_team(root: &std::path::Path, include_team: bool) -> anyhow::Result<ScanReport> {
    use walkdir::WalkDir;
    let mut report = ScanReport {
        findings: Vec::new(),
        scanned_files: 0,
        excluded_assets: Vec::new(),
    };
    for entry in WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            !(entry.depth() == 1
                && (entry.file_name() == ".git" || (!include_team && entry.file_name() == "Team")))
        })
    {
        let entry = entry?;
        if entry.file_type().is_symlink() || !entry.file_type().is_file() {
            continue;
        }
        match scan_file_outcome(entry.path()) {
            ScanOutcome::ScannedClean => report.scanned_files += 1,
            ScanOutcome::ExcludedAsset => report.excluded_assets.push(entry.path().to_owned()),
            ScanOutcome::UnsupportedOrBinary => anyhow::bail!(
                "{} is unsupported/binary; refusing unscanned candidate (only image/PDF assets are exempt)",
                entry.path().display()
            ),
            ScanOutcome::Findings(lines) => {
                report.scanned_files += 1;
                for line in lines {
                    report.findings.push(SecretFinding {
                        path: entry.path().to_path_buf(),
                        line,
                    });
                }
            }
            ScanOutcome::Oversized => anyhow::bail!(
                "{} exceeds the {}-byte secret scan limit; refusing unscanned candidate",
                entry.path().display(),
                MAX_SCAN_BYTES
            ),
            ScanOutcome::Error(kind) => {
                anyhow::bail!("cannot scan {} ({kind:?})", entry.path().display())
            }
        }
    }
    report.excluded_assets.sort();
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn lfs_rules_agree_with_git_check_attr() {
        let attributes = "* text=auto eol=lf\n\
*.svg filter=lfs diff=lfs merge=lfs -text\n\
*.PNG filter=lfs\n\
/root-only.pdf filter=lfs\n\
docs/*.pdf filter=lfs\n\
assets/** filter=lfs\n\
**/scans/*.jpg filter=lfs\n\
keep?.jpg filter=lfs\n\
assets/raw/*.txt -filter\n\
legacy/*.svg !filter\n\
other/*.svg filter=custom\n";
        let paths = [
            "a.svg",
            "deep/dir/b.svg",
            "c.png",
            "c.PNG",
            "root-only.pdf",
            "sub/root-only.pdf",
            "docs/x.pdf",
            "docs/sub/x.pdf",
            "assets/a.txt",
            "assets/raw/b.txt",
            "assets/raw/c.bin",
            "scans/a.jpg",
            "x/scans/a.jpg",
            "x/scans/y/a.jpg",
            "keep1.jpg",
            "keep12.jpg",
            "legacy/old.svg",
            "legacy/sub/old.svg",
            "other/o.svg",
            "plain.md",
        ];
        let repo = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            Command::new("git")
                .arg("-C")
                .arg(repo.path())
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap()
        };
        assert!(git(&["init", "-q"]).status.success());
        std::fs::write(repo.path().join(".gitattributes"), attributes).unwrap();
        let rules = LfsRules::load(repo.path()).unwrap();
        let mut mismatches = Vec::new();
        for path in paths {
            let out = git(&["check-attr", "filter", "--", path]);
            let git_lfs = String::from_utf8(out.stdout)
                .unwrap()
                .trim_end()
                .ends_with(": filter: lfs");
            if git_lfs != rules.tracks(path) {
                mismatches.push(format!(
                    "{path}: git={git_lfs} vesica={}",
                    rules.tracks(path)
                ));
            }
        }
        assert!(mismatches.is_empty(), "{mismatches:#?}");
        // Guard against a vacuous pass: Git itself reports exactly these 11 paths as LFS
        // (legacy/sub/old.svg is not matched by `legacy/*.svg !filter`, so `*.svg` applies).
        assert_eq!(paths.iter().filter(|p| rules.tracks(p)).count(), 11);
    }

    #[test]
    fn scanner_ignores_key_vault_lookup_but_still_flags_literal_assignments() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("credential-lookup.py");
        std::fs::write(&path, "password = kv_get(vault, name)\n").unwrap();
        assert_eq!(scan_file_outcome(&path), ScanOutcome::ScannedClean);

        std::fs::write(&path, "password = 'not-a-real-secret-value'\n").unwrap();
        assert_eq!(scan_file_outcome(&path), ScanOutcome::Findings(vec![1]));
        std::fs::write(&path, "password: plaintext-value\n").unwrap();
        assert_eq!(scan_file_outcome(&path), ScanOutcome::Findings(vec![1]));
    }

    #[test]
    fn scanner_only_exempts_standalone_key_vault_lookups() {
        for line in [
            "password = kv_get(vault, name)",
            "password = kv_get (vault, nested(name)) # comment",
            "password = kv_get(vault, 'name);suffix'); other = 1",
        ] {
            assert!(!is_secret_line(line), "{line}");
        }
        for line in [
            "password = kv_get(vault, name) or 'not-a-real-secret-value'",
            "password = kv_get(vault, name)+'not-a-real-secret-value'",
            "password = kv_get (vault, name) + 'not-a-real-secret-value'",
            "password = kv_get(vault, name); api_key = 'not-a-real-secret-value'",
            "password = kv_get(vault, name);api_key='not-a-real-secret-value'",
            "password = kv_get(vault, name",
        ] {
            assert!(is_secret_line(line), "{line}");
        }
    }

    #[test]
    fn scanner_asset_exemption_and_end_of_bounded_text_are_explicit() {
        let root = tempfile::tempdir().unwrap();
        for extension in ["png", "jpg", "jpeg", "gif", "webp", "pdf"] {
            let path = root.path().join(format!("asset.{extension}"));
            std::fs::write(&path, [0xff, 0x00]).unwrap();
            assert_eq!(scan_file_outcome(&path), ScanOutcome::ExcludedAsset);
            assert!(scan_file(&path).unwrap().is_empty());
        }
        let marker = format!("ghp_{}", "A".repeat(36));
        let path = root.path().join("end.md");
        let mut bytes = vec![b' '; MAX_SCAN_BYTES as usize - marker.len()];
        bytes.extend(marker.as_bytes());
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(scan_file_outcome(&path), ScanOutcome::Findings(vec![1]));
        let path = root.path().join("nul.md");
        std::fs::write(&path, [b'a', 0]).unwrap();
        assert_eq!(scan_file_outcome(&path), ScanOutcome::UnsupportedOrBinary);
        assert!(scan_file(&path)
            .unwrap_err()
            .to_string()
            .contains("unscanned"));
    }

    #[test]
    fn snapshot_binary_candidate_is_explicitly_unscanned_and_not_committed() {
        let root = tempfile::tempdir().unwrap();
        personal::init(root.path(), "2026-11-23", false).unwrap();
        for args in [
            ["config", "user.name", "Test"],
            ["config", "user.email", "test@example.invalid"],
        ] {
            git_output(root.path(), &args).unwrap();
        }
        personal::snapshot(root.path(), "baseline").unwrap();
        let head = git_output(root.path(), &["rev-parse", "HEAD"]).unwrap();
        std::fs::write(root.path().join("unsupported.md"), [0xff, 0xfe]).unwrap();
        let error = personal::snapshot(root.path(), "unsafe")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("unscanned") && error.contains("unsupported.md"),
            "{error}"
        );
        assert_eq!(
            git_output(root.path(), &["rev-parse", "HEAD"]).unwrap(),
            head
        );
        assert!(scan_secrets(root.path()).is_err());
    }

    #[test]
    fn scanner_distinguishes_clean_unsupported_and_error_candidates() {
        let root = tempfile::tempdir().unwrap();
        let clean = root.path().join("clean.md");
        let binary = root.path().join("binary.bin");
        std::fs::write(&clean, "ordinary harmless text\n").unwrap();
        std::fs::write(&binary, [0xff, 0xfe, 0x00]).unwrap();

        assert_eq!(scan_file_outcome(&clean), ScanOutcome::ScannedClean);
        assert_eq!(scan_file_outcome(&binary), ScanOutcome::UnsupportedOrBinary);
        assert_eq!(
            scan_file_outcome(&root.path().join("missing.md")),
            ScanOutcome::Error(std::io::ErrorKind::NotFound)
        );
    }

    #[test]
    fn scanner_classifies_size_boundary_without_echoing_candidate_content() {
        let root = tempfile::tempdir().unwrap();
        let marker = format!("ghp_{}", "A".repeat(36));
        for size in [1_999_999, 2_000_000, 2_000_001] {
            let candidate = root.path().join(format!("boundary-{size}.md"));
            let mut bytes = marker.as_bytes().to_vec();
            bytes.resize(size, b' ');
            std::fs::write(&candidate, bytes).unwrap();

            let outcome = scan_file_outcome(&candidate);
            if size <= MAX_SCAN_BYTES as usize {
                assert_eq!(outcome, ScanOutcome::Findings(vec![1]), "size={size}");
            } else {
                assert_eq!(outcome, ScanOutcome::Oversized);
                let diagnostic = scan_file(&candidate).unwrap_err().to_string();
                assert!(diagnostic.contains(&candidate.display().to_string()));
                assert!(!diagnostic.contains(&marker));
            }
        }
    }

    #[test]
    fn snapshot_refuses_oversized_candidate_without_disclosing_contents() {
        let root = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .arg("-C")
                .arg(root.path())
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "git failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        git(&["init", "-q"]);
        git(&["config", "user.name", "Vesica Test"]);
        git(&["config", "user.email", "vesica@example.invalid"]);
        std::fs::write(root.path().join(".gitignore"), "/Team\n").unwrap();
        git(&["add", ".gitignore"]);
        git(&["commit", "-q", "-m", "initial"]);
        let old_head = git_output(root.path(), &["rev-parse", "HEAD"]).unwrap();
        let note = root.path().join("large.md");
        let marker = format!("ghp_{}", "A".repeat(36));
        let mut bytes = marker.clone().into_bytes();
        bytes.resize(2_000_001, b' ');
        std::fs::write(&note, bytes).unwrap();

        let result = personal::snapshot(root.path(), "snapshot");

        let diagnostic = result
            .as_ref()
            .expect_err("snapshot must refuse an oversized unscanned candidate")
            .to_string();
        assert!(
            diagnostic.contains("large.md"),
            "unexpected diagnostic: {diagnostic}"
        );
        assert!(!diagnostic.contains(&marker));
        assert_eq!(
            git_output(root.path(), &["rev-parse", "HEAD"]).unwrap(),
            old_head
        );
        assert_eq!(
            git_output(root.path(), &["status", "--porcelain"]).unwrap(),
            "?? large.md"
        );
    }

    #[test]
    fn reports_credential_matches_without_including_the_secret_value() {
        let root = tempfile::tempdir().unwrap();
        let note = root.path().join("note.md");
        let secret = "ghp_1234567890abcdefghijklmnopqrstuvwxyzABC";
        std::fs::write(&note, format!("safe text\n{secret}\n")).unwrap();
        let findings = scan_secrets(root.path()).unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, note);
        assert_eq!(findings[0].line, 2);
        assert!(!format!("{:?}", findings[0]).contains(secret));
    }
}
