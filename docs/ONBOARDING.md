# Vesica Onboarding

> **Prototype notice:** Vesica is the product name; Agent Home Kit is the historical plan name. This checkout has working local install/status/uninstall slices, not the complete team setup. The top-level README quick start is for a disposable root only, not a production-ready procedure or permission to use a real home. Foundry access and private shared-home repository access are external prerequisites and remain unresolved.

## Vesica rename and compatibility

**The installed program and CLI are named `vesica`;** the historical project/plan/repository may be called Agent Home Kit or Agent Home. The public repository/download URL remains `ac-gls/vesica`. The shared-home config stays `agent-home.toml`. To avoid orphaning existing install records, the manifest continues at `~/.config/agent-home/manifest.json`, and existing `AGENT_HOME_REPO`, `AGENT_HOME_ROOT`, and `AGENT_HOME_ALLOW_NON_WSL` variables remain accepted. The bootstrap accepts `VESICA_*` variables first, with legacy variable fallback. Uninstall handles both historical `agent-home` blocks and new `vesica` blocks. This identity change does not migrate an existing installation directory.

## What currently works

- A Git identity is required by the commands that commit: `vault snapshot`, `new-skill` and `share`. Set it with `git config --global user.name "Your Name"` and `git config --global user.email "you@example.com"` (or per repository). `doctor` reports whether one is available; without it those commands fail with Git's "Author identity unknown", and nothing is written.
- `doctor` runs a read-only Linux preflight: platform (OS, architecture, distro, kernel), required commands `git`, `gh`, `curl` and `sha256sum` (a missing one is a blocker and makes `doctor` exit non-zero), and optional `az` and `node` (checked against the team's `minimum.node`). WSL detection is informational only.
- `doctor --profile core|developer|lead` selects a profile, and its JSON report lists the repos for that profile. Profiles nest: `core` is the vault, rules, skills, roles and model config, with **no repositories**. `developer` adds repositories (and Herdr, not yet implemented). `lead` adds Hermes (not yet implemented). In `agent-home.toml`, a repo's `profiles` may list `developer` and/or `lead`; an empty list means both, and listing `core` is rejected.
- `install --dry-run` prints the supported install plan without mutating the chosen home, including `Would clone:` lines when `--repos-dir` is given.
- `install --repos-dir <dir>` (developer/lead profiles) clones missing profile repositories. Existing destinations are never modified, and `uninstall` keeps the clones.
- Wiring covers four harnesses: managed blocks in Claude Code (`~/.claude/CLAUDE.md`) and Codex (`~/.codex/AGENTS.md`), `instructions` merged into OpenCode's `~/.config/opencode/opencode.json` (your own entries and comments are kept), and `COPILOT_CUSTOM_INSTRUCTIONS_DIRS` exported for the Copilot CLI. Skill links go to `.agents/skills` and `.claude/skills`. With the **lead** profile, install *prints* the Hermes command plan (`hermes --profile … config set skills.external_dirs` / `skills.create_dir`, and running Hermes from the vault) rather than editing Hermes' own configuration.
- Role generation is partial: OpenCode-only generation exists locally but is unpublished; Claude/Copilot role generation is unsupported. The broader plan's per-agent mapping depends on an S3 field map that the discovery spike has not produced.
- `install` links the local shared home at `~/Team` (or an explicit test root), adds managed imports to Claude Code and Codex instruction files, and links discovered skill directories to `.agents/skills` and `.claude/skills`.
- `install` writes `~/.config/agent-home/config.env` exporting `<PREFIX>_HOME` (the shared home), `<PREFIX>_PROFILE` and, for developer/lead with `--repos-dir`, an absolute `<PREFIX>_REPOS`. `<PREFIX>` is `team.env_prefix`. A managed block in `~/.bashrc` sources it, so open a new shell after installing. `<PREFIX>_VAULT` arrives with the vault step. Both files are managed blocks: an existing `~/.bashrc` is backed up and restored byte-for-byte by `uninstall`, and `config.env` is removed.
- `update` installs a published release of the app itself: it downloads the release artifact and adjacent `SHA256SUMS`, verifies the artifact's SHA-256 against that file and checks that the extracted binary reports the requested tag's version, then replaces the binary and re-links your setup from the recorded manifest. This verifies integrity against the downloaded checksum, not publisher identity; signed release verification is not implemented. `--channel alpha` includes pre-releases, while `--channel stable` excludes them. `--dry-run` verifies without replacing. The planned `main` channel (builds from the main branch) is not implemented; only published releases are used.
- `share <note> --area <name>` (or `--decisions`) promotes a personal note into the shared home for review. It prints the whole plan and writes nothing until you pass `--yes`. The work happens on a `share/<note>` branch; `lint` and `vault-scan` must pass or the branch is rolled back. Add `--open-pr` to require authenticated `gh`, push the branch, create a PR against `main`, and verify its open state, branch, and pushed commit SHA. If PR creation or verification fails after push, the command reports that the branch remains pushed and that the PR is not verified.
- `sync-standards --dry-run --home-repo <shared> --repos-dir <dir>` plans copying each `Standards/*.md` into an opted-in checkout as `.github/instructions/<name>.instructions.md`. A repository opts in with `standards = true` on its `[[repos]]` entry. The command writes nothing; opening the PRs needs separate approval.
- `new-skill <name> --home-repo <shared>` scaffolds a skill on a `skill/<name>` branch, committed locally and not pushed. Add `--description 'Use when …'`, or the scaffold carries a TODO placeholder. It refuses a dirty checkout, an existing skill or branch, and unsafe names. Run `vesica lint` and `vesica vault-scan` before pushing, then open the PR.
- `status` inspects the installer manifest.
- `vault init --path <dir>` creates a personal vault (skeleton plus Git repository). `vault fix` adopts an existing folder without overwriting anything. `vault check` validates the vault contract, `vault new-note --task <t> --agent <a>` writes a ledger note, and `vault snapshot` commits the vault, never including `Team/`. `--path` also comes from `VESICA_VAULT`.
- `install --vault <dir>` (install step 3) creates or adopts that vault, links the shared home at `<vault>/Team` instead of `~/Team`, exports `<PREFIX>_VAULT`, and imports the vault's `AGENTS.md` into Claude and Codex. If `<vault>/Team` already is the shared-home checkout, no link is made. Switching an existing install to `--vault` removes the old `~/Team` link if it's unmodified. `uninstall` removes the link and keeps the vault.
- `uninstall` removes or restores only entries that pass verification; modified or unverifiable entries are retained.
- `lint --home-repo <path>` checks area README coverage, 1 MB file limit, internal wiki links, personal paths, heuristic email patterns (`VSH007`), credential patterns (`VSH006`), and policy-area frontmatter: valid YAML (`VSH008`), required fields including owner/tags (`VSH009`), allowed authority (`VSH010`), and required source for mirror/digest notes (`VSH011`). These rules apply within `Knowledge/`, `Decisions/`, and `Templates/`; area-root README files without frontmatter are tolerated for compatibility, and template-variable fields must conform to valid YAML (not skipped wholesale). Findings are secret-safe; heuristics do not constitute complete DLP/policy enforcement.
- `vault-scan --path <directory>` flags common credential patterns by path and line without printing matched values.

If something refuses or fails, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md).

## Build and test locally

Prerequisites: Rust toolchain from `rust-toolchain.toml`, Git, and a local shared-home directory containing `AGENTS.md` and a valid `agent-home.toml`. The fixture is suitable for tests only.

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p vesica
cargo run -p vesica -- --help
```

The shell bootstrap also has network-free integration coverage: `bash tests/install.sh` creates a temporary fixture release and tests Linux host gating, checksum validation and argument forwarding. It needs an exec-capable temp directory; if `/tmp` is mounted `noexec`, set `VESICA_TEST_TMP_ROOT` to another directory. Its checksum-failure case generates a dummy digest at runtime; no real secrets are used.

## Safe local trial

Use a disposable directory, not the real home, first:

```sh
cargo run -p vesica -- doctor --home-repo tests/fixtures/shared-home
cargo run -p vesica -- doctor --json --home-repo tests/fixtures/shared-home
cargo run -p vesica -- install --home-repo tests/fixtures/shared-home --root /tmp/vesica-test --dry-run
```

Only after inspecting the plan, use the same temporary root without `--dry-run`, then inspect it using `status --root /tmp/vesica-test`. Exercise conservative removal with `uninstall --root /tmp/vesica-test`. Disposable homes are okay for trials; a real home is not approved. Dogfooding or a successful dry run does not authorize real-home use.

For scanner development, run against a disposable fixture—not a synced vault with real credentials:

```sh
cargo run -p vesica -- vault-scan --path tests/fixtures/shared-home
```

A match prints only file and line, returns a non-zero exit, and intentionally does not echo the detected value. The scanner is heuristic; a clean scan is not proof that no secrets exist.

## Current scope gaps

- `lint --home-repo <path>` validates Knowledge/Decisions/Templates README coverage, 1 MB file limit, internal wiki links, personal paths and email-address patterns, and invokes the common-pattern credential scanner. Diagnostics contain relative paths, line numbers and stable rule IDs, never matched text. This is heuristic, not full vault-policy or DLP coverage.
- Integration gaps remain: Vesica does not clone/bootstrap a private team home or provide Foundry setup/auth probes or Herdr orchestration. Windows interoperability is unvalidated. Claude/Copilot role generation is unsupported; OpenCode role generation exists locally but is unpublished, and Hermes runtime configuration remains a printed plan. `doctor` does not perform live harness, Foundry, Windows or Herdr checks.
- `update` is implemented for published releases: it verifies the downloaded artifact against adjacent `SHA256SUMS` and checks that the binary reports the requested tag's version before replacement, then re-links from the manifest. This does not authenticate publisher provenance; signatures are not implemented, and the planned `main` channel is unavailable. Only published releases are used. This is a narrow update capability, not evidence that updates or the prototype are generally safe for pilot use.
- Recovery is guarded but best-effort for returned errors: conflicts and intervening edits are preserved and reported, but rollback failures may leave partial state. Update's managed re-link recovery uses a disk journal retained on conflicts or cleanup failures and blocks retry while pending recovery exists; the outer binary's pre-update state is held only in memory. Ordinary install has no durable standalone recovery journal. These mechanisms do not provide end-to-end crash/power-loss-durable recovery or rollback of arbitrary candidate-process writes. Manifest commits use uniquely created temporary files with restricted Unix permissions.
- Native Linux x86_64 is the supported platform; Windows/WSL interoperability is optional and unvalidated. Native lifecycle workflows do not by themselves establish a real-home pilot or verify an uncommitted tree.

**A real-home pilot is not approved.** Disposable homes are okay; do not use this prototype on a real home. Before reconsidering a pilot, all of these remain gates: resolve private-repository/org permissions and Foundry prerequisites; close the required integration and test gaps; review and follow the [update recovery guidance](TROUBLESHOOTING.md#vesica-update), including its limits on rollback, retained journals, and crash/power-loss recovery; complete a recovery plan for the intended operator and machine; and obtain separate, explicit approval from both the machine owner and the release approver. The **release approver** must be a named person explicitly delegated by the Vesica project/release owner to approve pilot use of the exact published tag, and must confirm that tag points to the reviewed commit; this is a separate approval from the machine owner's. The delegator's authority must be verified from an owner-controlled private record or roster (the pilot approval record may itself name the project owner or authorized delegator), not inferred from CODEOWNERS membership or the automated release workflow; if no prior authorized owner designation exists, the pilot remains blocked pending explicit designation by an organization or repository owner. The delegation and both dated human approvals must be recorded in a private, access-controlled pilot approval record available to the machine owner, the delegated approver and authorized reviewers. Keep the gate evidence, reviewed plans and outcome in that record. This is a manual approval: the current tag-triggered release workflow has no human approval gate and does not enforce the pilot sign-off. Do not put approver identities, pilot metadata, evidence or outcome in public issues; if a public reference is needed, use only a non-identifying opaque record reference. Obtain informed consent and minimize details before publishing any identifying or pilot-specific information.

In addition, require passing S7/S8 lifecycle evidence for the exact commit under consideration from the tag-triggered `.github/workflows/release.yml` `verify` job on Ubuntu 24.04 and Ubuntu 22.04. Before publication, this job bootstraps the release candidate from the exact Actions build artifact and runs the lifecycle on both hosts. Review both candidate-evidence artifacts from the same successful workflow run; confirm each records the exact commit SHA, candidate binary version, host/distro and passing results, and that the SHA matches the tag's commit. Before promotion, the `publish` job downloads the draft release assets and byte-compares both the tarball and `SHA256SUMS` with that same run's Actions build artifact, verifies the checksum and tag-to-commit binding, then makes the draft public. This ties the candidate bytes exercised by `verify` to the release assets that are promoted. The workflow definition alone, source-build lifecycle jobs, release dry-run checks, historical runs, fixture/local tests by themselves, or WSL/container runs do not substitute for evidence from both candidate-verification jobs in the exact successful run. The lifecycle remains disposable-HOME validation, not proof of real-home safety. Until every prerequisite, evidence and recovery gate is reviewed and both approvals are recorded, restrict use to disposable homes. This document and a successful dry run do not grant real-home permission.

Even if those gates are met, they do not make Vesica generally pilot-safe: any separately approved first pilot must be limited to one named operator and one owner-observed native Linux x86_64 machine, one pinned published tag, no sudo or unattended/bulk operation, and a verified backup of affected files and the vault. Before deciding whether to authorize any state-changing invocation, run the read-only doctor and inspect install/update dry runs using explicit, resolvable paths. For example, replace the shared-home and tag placeholders below with the valid checkout and published tag, and keep all trial paths disposable and separate from the operator's real home:

```sh
SHARED_HOME=/absolute/path/to/valid/shared-home-checkout
TRIAL_ROOT=/tmp/vesica-preflight/root
TRIAL_VAULT=/tmp/vesica-preflight/vault
TRIAL_REPOS=/tmp/vesica-preflight/repos
TRIAL_BIN=/tmp/vesica-preflight/bin/vesica
TAG=vX.Y.Z # replace with the exact published tag

vesica doctor --home-repo "$SHARED_HOME" --profile developer
vesica install --home-repo "$SHARED_HOME" --profile developer \
  --root "$TRIAL_ROOT" --vault "$TRIAL_VAULT" --repos-dir "$TRIAL_REPOS" --dry-run
vesica update --tag "$TAG" --root "$TRIAL_ROOT" --repos-dir "$TRIAL_REPOS" \
  --target "$TRIAL_BIN" --dry-run
```

`doctor` needs the shared-home checkout path (and optional profile); it has no root, vault or repos-dir option. For install, pass the intended `--root`, and include `--vault` and `--repos-dir` only when those are part of the setup being checked. Update has no `--home-repo` or `--vault` option: an actual update reads the manifest under `--root` and re-links using its shared-home, profile and vault values; `--repos-dir` supplies the repository directory for the re-link. That manifest's shared-home path must itself resolve to the intended checkout. Update's `--dry-run` downloads and verifies the release artifact but does **not** validate or preview those manifest-based re-link/config changes. Also, on the artifact-download path, update creates the target's parent directory before verification even with `--dry-run`; use a disposable target path, as in this example. Thus the update command above is only an artifact-verification example, not a preflight of an existing install's manifest. To exercise the manifest context safely, use a disposable copy of the intended install state and binary, with the copied manifest's shared-home path resolving to the checkout being reviewed; never point these commands at the active home. Do not substitute the active Vesica binary or a real home. Stop on an unexpected install plan, refusal or recovery/rollback warning. Preserve any recovery journal for owner-led resolution. Record the commit, tag, checksum, evidence, approvals, reviewed plan and outcome in the private pilot approval record. These checks do not authorize real-home use; proceed only after every gate and both recorded approvals are in place.
