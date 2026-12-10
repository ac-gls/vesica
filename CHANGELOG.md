# Changelog

All notable changes to this project are documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0-alpha.8] - 2026-12-09

Eighth pre-release. Includes the reviewed writeback fixes from PRs #62 and #63
and the public-safe pilot record template added in PR #59. For disposable trials
only; this release does not authorize use against a real home.

### Fixed
- Allow secret-scan-safe Key Vault lookups such as `password = kv_get(...)`
  without suppressing detections of literal credentials.
- Make `share --open-pr` authenticate before pushing, validate that the single
  push destination matches the GitHub fetch repository, create the pull request,
  and verify the returned PR metadata against the pushed branch and commit.
- Document the separate private record, integration review, recovery plan, and
  human-approval gates for any proposed home pilot.

### Verification
- The exact checksummed release candidate must pass bootstrap and S7/S8 lifecycle
  verification on native Ubuntu 22.04 and 24.04 before public publication. WSL or
  local source-build results are supplemental and do not replace those release gates.

### Known limitations
- Prototype for disposable trials only; no published release authorizes a
  real-home pilot. Private Team-home bootstrap and Foundry/Herdr integration
  remain incomplete pending owner review.

## [0.1.0-alpha.7] - 2026-12-08

Seventh pre-release. Includes PR #57, which fixes draft release discovery for
tag-triggered candidate verification. The previously pushed alpha.6 tag still
points to the workflow before this repair, so its failed candidate was not
published; this version uses a new protected tag and must pass the complete
tag-triggered verification before publication. This release does not approve a
real-home pilot.

### Fixed
- Locate unpublished release candidates through the releases collection,
  selecting the exact tag for stage retries and final promotion.
- Keep the existing draft metadata, artifact identity, checksums and tag-commit
  checks while recovering safely from an interrupted upload.

### Verification
- Tag-triggered candidate bootstrap and native S7/S8 lifecycle checks on Ubuntu
  22.04 and 24.04 are required before publication; no alpha.7 candidate run has
  occurred yet.

### Known limitations
- Prototype for disposable trials only; no real-home pilot is authorized by a
  published release. Private Team-home bootstrap and Foundry/Herdr integration
  remain incomplete pending owner review.

## [0.1.0-alpha.6] - 2026-12-08

Sixth pre-release. Includes the supervised-readiness changes merged in PR #55,
including the `serde_json` security update. Remains for disposable trials only;
this release does not approve a real-home pilot.

### Added
- Release publication stages a private draft candidate, verifies the exact
  built artifact with S7/S8 on Ubuntu 24.04 and 22.04, then publishes only
  after both lifecycle legs pass.
- Regression coverage for the release publication gate, personal-vault Git
  metadata privacy, secret-scan scope, and fail-closed handling of unknown
  uninstall manifest entry kinds.

### Changed
- Personal-vault Git metadata is kept private without changing permissions on
  adopted vault content; shared-repository configuration is preserved.
- Uninstall now rejects unsupported manifest entry kinds before mutation and
  handles legacy `file` entries conservatively.
- Update the locked `serde_json` dependency to 1.0.157 to address RustSec
  advisories RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659.
- Clarify disposable-only use, recovery limitations, and the separate human
  approval and tag-triggered evidence gates for any real-home pilot.

### Verification
- Pull request checks passed for the exact reviewed head, including workspace
  tests, Clippy, ShellCheck, content guard, supply-chain audit, release dry-run,
  and native lifecycle checks on Ubuntu 22.04 and 24.04.
- Post-merge CI passed on the published source commit; this alone is not the
  release-candidate verification required by the pilot checklist.
- The tag-triggered release workflow must verify the candidate artifact before
  publication. A published release still does not authorize real-home use.

### Known limitations
- Prototype release for disposable trials on native Linux x86_64; do not use on
  a real home directory without completing the separate private approval gates.
- Private team-home bootstrap and Foundry/Herdr integrations remain unimplemented;
  whether these block a specific pilot requires owner review.

## [0.1.0-alpha.5] - 2026-12-02

Fifth pre-release. Adds restrictive OpenCode role-tool allowlists, hermetic update
regressions, and explicit separation between restoring a repository-directory export
and authorizing repository clones. Includes the post-alpha.4 safety and recovery work
merged through PR #53. Still intended for disposable trials; see the limits below.

### Added
- Legacy Claude-style role tool lists are converted to restrictive OpenCode
  permissions: unspecified tools are denied and recognized tools are explicitly
  allowed. Invalid names, empty entries and mapping collisions are rejected.
- Deterministic permission-contract tests cover the effective rules using pinned
  OpenCode v1.19.6 semantics; the OpenCode CLI itself is not run by that test.

### Changed
- Native OpenCode tool maps preserve exact keys and boolean values.
- Update re-link restores the recorded repository directory to the shell environment
  without treating it as clone authorization. Cloning remains explicit via
  `--repos-dir` or its environment setting.
- Update subprocess tests clear inherited Vesica, Agent Home and Git selectors.
- All post-alpha.4 merged safety/recovery changes through main commit `23543b5` are included.

### Fixed
- Tool-list parsing now rejects empty, unknown, malformed and colliding legacy names
  rather than emitting an ineffective or permissive OpenCode configuration.
- Update regressions prove flagless re-link does not plan clones and that an explicit
  repository-directory option still authorizes cloning.

### Verification
- Local workspace: 452 tests passed; formatter and warning-denied Clippy passed.
- Focused update and agent-wiring tests: 49 passed.
- Release dry-run/build and published-release lifecycle verification will be run by
  the tag-triggered GitHub Actions workflow.

### Known limitations
- Prototype release for disposable trials on native Linux x86_64; do not use on a
  real home directory. The permission contract test is deterministic and does not
  invoke OpenCode itself.

- Local, unpublished safety remediation: exclusive atomic-file collision/failure coverage; original-mode/private-backup matrices; managed replacement ownership; absolute-root lifecycle and symlink-ancestor refusal; selected-vault and Git-selector isolation; share failure/retry preservation; personal writer containment; resumable uninstall checkpoints; configuration symlink refusal; and shared planner/lint parity.
- Install prepares and syncs local-state persistence before unmanaged vault initialization, committing machine facts only after managed actions succeed. The non-root permission-denial regression now preserves the original vault inventory.
- Update validates target type before execution, keeps equal-version dry-run nonmutating, invokes the verified new executable once, and guards binary plus installer-managed recovery across relink/acceptance/cleanup. Conflicts retain actionable recovery journals; this is not arbitrary crash recovery.
- Bootstrap verifies successful staged identity before replacement; missing/non-executable/malformed/nonzero/wrong-version cases preserve the existing binary.
- Personal inbound links resolve the first existing contained target, preserving reader-relative shadows and wrong-extension targets instead of redirecting same stems.
- Updater recovery includes stale generated files, reverses its own deletion when prune checkpoint persistence fails, restores a committed manifest after first-seal failure, and retains an in-memory checkpoint through partial journal cleanup.
- Supply-chain advisory RUSTSEC-2026-0592: upgrade dev-dependency transitive `url` from 2.5.8 to 2.5.9 (and `form_urlencoded` 1.2.3), without an advisory ignore. Cargo deny passes against the updated lockfile.

### Changed
- Role parsing uses maintained `yaml_serde 0.10.7` / `libyaml-rs 0.3.0` instead of the unmaintained `unsafe-libyaml` backend (RUSTSEC-2024-0449); Cargo audit with denied warnings passes without an ignore.
- Scan reports, snapshot and share/lint mutation gates explicitly report excluded/unscanned binary assets separately from scanned text. Exempt assets are not evidence of clean content; unsupported/oversized/read-error text remains fail-closed.
- Reconcile architecture, troubleshooting and security descriptions with recovery limitations, implemented harness wiring, explicit push behavior and native CI versus local evidence. Unpublished changes still require final combined checks and independent approval before real-home use.

## [0.1.0-alpha.4] - 2026-11-20

Fourth pre-release, still a prototype for disposable trials on native Linux x86_64. It adds the
machine-local configuration layer and the versioning surface: the shared home and the project
repositories become configuration properties rather than flags, and a machine can pin the home with
both sides checking that they agree.

### Added
- Machine-local configuration (plan F8): `<root>/.config/agent-home/config.toml` holds `home_repo`,
  `profile`, `vault`, `repos_dir` and machine-local `[[repos]]`. Values resolve in a fixed order —
  command-line flag, environment variable, the local file, the team `agent-home.toml`, then the
  built-in default — and `doctor` prints the layer behind the shared home and the profile, so a
  surprising value can be traced. `install` persists what it resolved, so later commands need no
  flag. A local repository entry replaces the team entry of the same name, and local-only entries are
  appended: one repository is one entry. Reuses the team file's repository validation and its
  credential-like-key guard.
- `vesica config list|get` (plan F9): read-only view of every resolved value with the layer that
  supplied it, plus `--json` (`{key: {value, source}}`). `config set` is not implemented yet (read-only first).
- Versioning surface (plan F11): the local config gains a `[home]` table with `ref` — pin a release
  (`v10.5`) or float a branch (`main`); the shared home's `[minimum]` gains `vesica` and `home`.
  `doctor` **blocks** when the running CLI is older than `[minimum] vesica`, or when the checkout is
  older than `[minimum] home`, naming both versions and what to do. `install` refuses a checkout that
  is not at the pin and records the ref it installed from as `home_ref`; `team pull` will not move a
  pinned checkout; `status` reports drift informationally, counting **local** tags only and never
  fetching. A release pin requires the checkout to be *at* that release, a floating pin requires the
  *branch*, and a requirement that cannot be parsed is never a blocker.
- Agent wiring (plan §5.2 / F3.4): **OpenCode** and **Copilot CLI** join Claude Code and Codex.
  - OpenCode: `instructions` is merged into `~/.config/opencode/opencode.json` (JSONC), preserving comments, formatting and the user's own entries — the merge adds only missing paths and is idempotent.
  - Copilot CLI: `COPILOT_CUSTOM_INSTRUCTIONS_DIRS` is exported from `config.env` with the shared home (and the vault, with `--vault`). The name is fixed by Copilot, so it doesn't take the team's env prefix.
  - Hermes (lead profile): install prints the command plan (`hermes --profile … config set skills.external_dirs`, `skills.create_dir`, and running Hermes from the vault) instead of editing Hermes configuration, which stays Hermes' own business.
  - `install` now says which harnesses are wired.
- Merged files (`MergeJsonc`/`MergeToml`) are a first-class manifest kind. They are backed up before the first merge, verified on reinstall, and on uninstall restored **byte-for-byte** from the backup (or removed when Vesica created the file). A merged file you edited afterwards is kept and reported.
- Lifecycle coverage for all of the above (4 checks).

### Fixed
- `vesica config`'s options were rejected after the subcommand (`config list --root <dir>` failed with
  "unexpected argument"), because clap requires a parent's options to precede its subcommand. They are
  now global, so either order works.
- `MergeJsonc`/`MergeToml` actions were recorded as manifest kind `file`, which install's own preflight and `uninstall` rejected: any install that merged a JSON/TOML file could not be reinstalled or uninstalled. Found by the OpenCode wiring's idempotence test.

## [0.1.0-alpha.3] - 2026-11-18

Third pre-release, still a prototype for disposable trials on native Linux x86_64. It brings the release in line with the documented command set: `share`, `new-skill` and `sync-standards` exist here (they did not in `alpha.2`, which ONBOARDING already described), alongside `install --vault` and `update`.

### Added
- `doctor` (text and `--json`) reports whether a **Git identity** is available, as an optional entry: the commit-writing commands (`vault snapshot`, `new-skill`, `share`) need one, while `install` does not. It is informational and never a blocker.

### Added
- `vesica share <note> --area <name> | --decisions` (plan §5.4, D26, S9): promote a personal note into the shared home as a reviewed PR.
  - **Nothing happens without `--yes`**: without it (or with `--dry-run`) the full plan prints and nothing is written, so cancelling before confirmation leaves no trace.
  - The promotion happens on a **`share/<note>` branch**; trunk is never written. `--open-pr` checks `gh` authentication, pushes only when asked, then creates a PR and verifies the read-back metadata (open state, base `main`, branch and pushed SHA).
  - **Links are handled, not assumed:** a `[[Team/…]]` link is the vault's view, so it's rewritten to the shared-home path; a link that cannot resolve in the shared home is refused, or converted to plain text with `--drop-unresolved-links`.
  - Inbound links in personal notes that point at the promoted note are rewritten to `[[Team/…]]`.
  - `owner` (your Git name, or `--owner`) and `authority: working` are added to the frontmatter when absent. `source` is only required for `mirror`/`digest` notes, so a promoted note doesn't need it.
  - `lint` and `vault-scan` gate the commit. A failed gate rolls the branch back **and removes the staged note**, leaving the checkout exactly as it was.
  - `--move` removes the personal note after the commit succeeds; by default it's kept.

### Added
- `vesica sync-standards --dry-run` (plan §5.4), with the per-repo opt-in being **`standards = true`** on a `[[repos]]` entry in `agent-home.toml` (decision D-I). It plans copying each `Standards/*.md` into an opted-in checkout as `.github/instructions/<name>.instructions.md`, reporting `Would create`, `Would update` or `unchanged` per file, and never writes anything. Repos that aren't opted in or aren't cloned are reported and skipped. Anything but `--dry-run` refuses, because opening the PRs needs separate approval.
  - `schemas/agent-home.schema.json` documents the flag, and the parser/schema parity corpus covers it (`standards` must be a boolean).

### Added
- `vesica new-skill <name>` (plan §5.4): scaffolds `Agents/Skills/<name>/SKILL.md` in the shared home **on a new `skill/<name>` branch**, committed locally and never pushed, so a person edits it and opens the PR. It refuses a dirty checkout, an existing skill, an existing branch, and unsafe names (1–64 lowercase characters, digits, `-` or `_`). `--description` sets the one-line description; without it the scaffold carries a visible TODO placeholder. The scaffold passes `vesica lint` and `vesica vault-scan` as-is. `--dry-run` prints the plan.
  - A shared home that isn't a Git repository is scaffolded without a branch or commit.
  - If the commit fails, the checkout is restored and the branch removed, so no half-written branch is left behind.

## [0.1.0-alpha.2] - 2026-11-18

Second pre-release, still a prototype for disposable trials on native Linux x86_64. Adds `vesica update`, which installs a newer release of the app itself after verifying its checksum and reported version, and the vault primitives and `install --vault` from the previous unreleased work.

### Added
- `vesica update` (plan §5.4): resolves a release (newest published, or `--tag`), downloads the tarball and `SHA256SUMS`, verifies the SHA-256, checks that the extracted binary reports the tag's version, replaces the binary atomically, then re-links from the recorded manifest. `--channel alpha` (default) includes pre-releases; `--channel stable` doesn't. `--dry-run` downloads and verifies but replaces nothing. Failures (checksum mismatch, missing checksum entry, wrong version) leave the installed binary untouched, and the staging directory is always removed.
  - The manifest now records the vault path, so a re-link after an update keeps `Team` where it is.
  - `VESICA_RELEASE_BASE_URL` and `VESICA_RELEASES_API_URL` override the download and release-list endpoints (used by tests, and usable against GitHub Enterprise mirrors).
- `schemas/doctor.schema.json` and `crates/agent-home/tests/doctor_schema.rs`: `doctor --json` is validated against the schema for both the ok and blocked reports, and 13 document mutations (unknown status or profile, `herdr` reported as green, a required command missing, and so on) must all be rejected.
- Install step 3 (decision D-H): `install --vault <dir>` (or `VESICA_VAULT`).
  - Creates the vault from the skeleton, or adopts an existing folder without overwriting anything.
  - Links the shared home at `<vault>/Team` instead of `~/Team`. No link is made when the shared-home checkout already lives there.
  - Exports `<PREFIX>_VAULT` and adds `@<vault>/AGENTS.md` to the Claude/Codex import block.
  - Vault scaffolding runs only after every install refusal, and `uninstall` keeps the vault.
- `install` removes symlinks recorded by an earlier install that it no longer plans (for example `~/Team` after switching to `--vault`), but only when they still point where Vesica put them. A link the user changed is kept and released from the manifest.
- `vesica vault init|fix|check|new-note|snapshot` (plan §5.1, §5.6, D30). The personal-vault skeleton and the ledger-note template are embedded from `assets/`.
  - `init` creates a vault in an absent or empty directory.
  - `fix` adopts an existing folder: it adds only what's missing, never overwrites, and makes sure `/Team` is ignored.
  - `check` is a read-only contract check: required entries, Git repository, Team excluded and untracked, and frontmatter with the allowed `type` values on every note outside `Team/`, `AGENTS.md` and `CLAUDE.md`. Findings report the rule, path and line, never note text.
  - `new-note` creates `Sessions/agent-runs/<date>_<task>_<agent>.md` and never overwrites.
  - `snapshot` commits the vault to its own repository with the person's Git identity and never includes `Team`. It refuses when `Team` isn't excluded or is already tracked, or when a file to be committed matches a secret pattern.
- `vault-scan` also detects AWS access key IDs.
- `lint` D28 and skill-lint rules (plan §5.5):
  - **VSH012:** `svg`/`png`/`jpg`/`jpeg`/`pdf` files must be LFS-tracked by the root `.gitattributes`. The matcher is checked against `git check-attr`.
  - **VSH013–VSH015:** `SKILL.md` under `Agents/` and `Standards/` needs valid frontmatter, a `name` matching its folder, and a description.
- Install step 2: `~/.config/agent-home/config.env` exports `<PREFIX>_HOME`, `<PREFIX>_PROFILE` and (developer/lead with `--repos-dir`) an absolute `<PREFIX>_REPOS`, single-quoted for POSIX shells. A managed block in `~/.bashrc` sources it. Both are managed blocks, so backups, modified-file refusal and byte-exact uninstall apply. Paths with line breaks, NUL or non-UTF-8 names are refused before any change. The S7 lifecycle checks the sourced values and the restore.
- JSON schemas `schemas/agent-home.schema.json` and `schemas/foundry.catalog.schema.json` (draft 2020-12) for shared-home authors, editors and CI. `crates/ah-core/tests/schema_parity.rs` runs a shared corpus of valid and invalid documents through both the CLI parser and the schema, and requires both to agree.

### Changed
- `team.env_prefix` must not start with a digit (it names shell variables); the parser and `agent-home.schema.json` both enforce it.

### Fixed
- `lint` size cap (VSH002) inspected `.git/`, so any real shared-home clone with a pack file over 1 MB failed. It also capped LFS-tracked files, which D28 exempts. Both are fixed.
- The fixture skill `second-skill` had invalid YAML frontmatter (an unquoted `: ` in its description), found by the new skill-lint.
- `foundry.catalog.json` whose root is a JSON array was accepted (serde reads structs positionally from arrays, so `["<tenant>"]` set the tenant). The catalog root must now be an object.

## [0.1.0-alpha.1] - 2026-11-18

First pre-release. It's a prototype for disposable trials on native Linux x86_64, not for real home directories. It installs only part of the target architecture: no shared-home bootstrap, `vesica share`, Foundry, Herdr or Hermes integration. Verified on Ubuntu 24.04 and 22.04 by the S7/S8 lifecycle suite, including against the published release binary.

### Changed
- Bootstrap supports native Linux x86_64; the WSL-only gate and `VESICA_ALLOW_NON_WSL` requirement are removed from `install.sh`. Non-Linux hosts are rejected.
- Installer tests verify platform gating with a fake `uname` and fail clearly on a `noexec` temp directory.
- `vesica doctor` runs a Linux preflight: platform/distro/kernel, required `git`/`gh`/`curl`/`sha256sum` (missing = blocker, non-zero exit), optional `az` and `node` against `minimum.node`. JSON adds `status`, `blockers`, `platform` and `prerequisites`.
- `vesica install --repos-dir <dir>` clones missing repositories for the `developer`/`lead` profiles (plan step 10). It's opt-in, never touches an existing destination, stages each clone in a temporary directory, has no Git prompts or `ext`/`fd` transports, and leaves repos in place on `uninstall`.
- `agent-home.toml` repository entries are validated: the name must be a single safe directory name, and option-like URLs and `ext::`/`fd::` URLs are rejected.
- **Breaking (config):** the `core` profile has no repositories (plan §3). A repo whose `profiles` includes `core` is rejected. An empty `profiles` list now means developer and lead; previously it also included core.

- Content-free guard `scripts/content-guard.sh` and the `content-guard` CI job (plan §5.5 / B8), with tests that seed each violation.
- `supply-chain` CI job: `cargo deny --locked check` and `cargo audit --deny warnings`. The licence allow-list is trimmed to the licences actually in use.

- Release pipeline: `scripts/build-release.sh` (static musl artifact, reproducible tarball, `SHA256SUMS`, version consistency checks), the `release-dry-run` CI job, and `.github/workflows/release.yml` (tag → GitHub Release → verify by bootstrapping the published release and running S7/S8 on Ubuntu 24.04/22.04).
- `docs/TROUBLESHOOTING.md`.

### Removed
- `chrono` (RUSTSEC-2026-0543, unmaintained). Backup timestamps now use a small tested UTC formatter.
- `serde_yaml` (deprecated) and its `unsafe-libyaml` dependency (RUSTSEC-2024-0449, unmaintained). Frontmatter lint uses `yaml-rust2`, with characterization tests pinning the previous semantics. The dependency graph went from 121 to 94 crates.

### Fixed
- TOML merge (`ah-config`) no longer drops comments when it replaces an existing value. The key's leading comment (including a file-header comment on the first key) and the value's inline comment are kept. It's covered by exact-byte and `insta` snapshot tests on realistic Codex/OpenCode configs.
- `uninstall` now restores a managed file byte-for-byte when the original had no final newline (previously it safely refused and left the block in place). Restoration is proven by re-applying the install transform to the verified backup and comparing against the current bytes.
- Repeat `install` no longer writes a new, unrecorded backup of a Vesica-created managed file (e.g. `~/.codex/AGENTS.md`) on every run.

### Added
- `tests/lifecycle-linux.sh` and the `lifecycle` CI job (Ubuntu 24.04/22.04 VM runners): S7 install/doctor/idempotence/refusal/uninstall lifecycle and S8 personal-vault/shared-home Git isolation evidence, published to the job summary.
- `vesica doctor`, `install`, `status`, `uninstall`, `lint`, `vault-scan`, `team status`, and guarded fast-forward `team pull` prototype commands.
- Cargo workspace scaffold (`agent-home`, `ah-core`, `ah-config`, `ah-wsl`, `ah-agents`, `ah-vault`, `ah-herdr`).
- `install.sh` bootstrap: pinned release download, sha256 verification, `--from-file` for local testing.
