#![cfg(unix)]

use ah_vault::personal::{fix, init, new_note, LedgerNote};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn mode(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn newly_created_vault_and_ledger_content_have_private_modes() {
    let temp = tempfile::tempdir().unwrap();
    let vault = temp.path().join("Personal");
    init(&vault, "2026-11-23", false).unwrap();

    assert_eq!(mode(&vault) & 0o077, 0, "vault root must be private");
    assert_eq!(mode(&vault.join("Inbox")) & 0o077, 0);
    assert_eq!(mode(&vault.join("AGENTS.md")) & 0o077, 0);

    std::fs::remove_dir_all(vault.join("Sessions")).unwrap();
    let note = LedgerNote {
        task: "task",
        agent: "agent",
        date: "2026-11-23",
        area: "test",
        title: None,
    };
    let relative = new_note(&vault, &note).unwrap();

    assert_eq!(mode(&vault.join("Sessions")) & 0o077, 0);
    assert_eq!(mode(&vault.join("Sessions/agent-runs")) & 0o077, 0);
    assert_eq!(mode(&vault.join(relative)) & 0o077, 0);
}

#[test]
fn git_metadata_stays_private_after_init_fix_and_snapshot() {
    for operation in ["init", "fix"] {
        let temp = tempfile::tempdir().unwrap();
        let vault = temp.path().join("Personal");
        if operation == "init" {
            init(&vault, "2026-11-23", false).unwrap();
        } else {
            std::fs::create_dir(&vault).unwrap();
            std::fs::set_permissions(&vault, std::fs::Permissions::from_mode(0o755)).unwrap();
            fix(&vault, "2026-11-23", false).unwrap();
        }
        assert_git_metadata_private(&vault, operation);
        assert_eq!(
            ah_vault::git::isolated(
                &vault,
                &["config", "--local", "--get", "core.sharedRepository"]
            )
            .unwrap()
            .trim(),
            "false"
        );

        ah_vault::git::user(&vault, &["config", "user.name", "Privacy Test"]).unwrap();
        ah_vault::git::user(&vault, &["config", "user.email", "privacy@example.invalid"]).unwrap();
        // Git config is test setup; restore the private mode before testing snapshot-created files.
        std::fs::set_permissions(
            vault.join(".git/config"),
            std::fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        std::fs::write(vault.join("Inbox/private.md"), "private snapshot content\n").unwrap();

        ah_vault::personal::snapshot(&vault, "private snapshot").unwrap();

        assert_git_metadata_private(&vault, "after snapshot");
    }
}

fn git(vault: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(vault)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args[0],
        String::from_utf8_lossy(&output.stderr)
    );
}

fn set_git_metadata_private(vault: &Path) {
    for entry in walkdir::WalkDir::new(vault.join(".git")) {
        let entry = entry.unwrap();
        let permissions = if entry.file_type().is_dir() {
            0o700
        } else {
            0o600
        };
        std::fs::set_permissions(entry.path(), std::fs::Permissions::from_mode(permissions))
            .unwrap();
    }
}

fn assert_git_metadata_private(vault: &Path, operation: &str) {
    for entry in walkdir::WalkDir::new(vault.join(".git")) {
        let entry = entry.unwrap();
        assert_eq!(
            mode(entry.path()) & 0o077,
            0,
            "{} has group/other permissions during {operation}",
            entry.path().display()
        );
    }
}

#[test]
fn snapshot_keeps_adopted_shared_repository_metadata_private() {
    for shared_mode in ["group", "all"] {
        let temp = tempfile::tempdir().unwrap();
        let vault = temp.path().join("Personal");
        std::fs::create_dir(&vault).unwrap();
        std::fs::write(vault.join(".gitignore"), "/Team\n").unwrap();
        git(&vault, &["init", "-q", "-b", "main"]);
        git(
            &vault,
            &["config", "--local", "core.sharedRepository", shared_mode],
        );
        git(&vault, &["config", "--local", "user.name", "Privacy Test"]);
        git(
            &vault,
            &["config", "--local", "user.email", "privacy@example.invalid"],
        );
        fix(&vault, "2026-11-23", false).unwrap();
        set_git_metadata_private(&vault);

        std::fs::write(vault.join("Inbox/private.md"), "private snapshot content\n").unwrap();
        ah_vault::personal::snapshot(&vault, "private snapshot").unwrap();

        assert_git_metadata_private(&vault, &format!("adopted shared={shared_mode} snapshot"));
        assert_eq!(
            ah_vault::git::isolated(
                &vault,
                &["config", "--local", "--get", "core.sharedRepository"]
            )
            .unwrap()
            .trim(),
            shared_mode,
            "snapshot should enforce privacy without rewriting an adopted repository's config"
        );
    }
}

#[test]
fn fix_does_not_change_modes_of_adopted_vault_entries() {
    let temp = tempfile::tempdir().unwrap();
    let vault = temp.path().join("Personal");
    std::fs::create_dir_all(vault.join("Inbox")).unwrap();
    let existing_file = vault.join("AGENTS.md");
    std::fs::write(&existing_file, "# existing rules\n").unwrap();
    let existing_dir = vault.join("Inbox");
    std::fs::set_permissions(&existing_file, std::fs::Permissions::from_mode(0o640)).unwrap();
    std::fs::set_permissions(&existing_dir, std::fs::Permissions::from_mode(0o750)).unwrap();

    fix(&vault, "2026-11-23", false).unwrap();

    assert_eq!(mode(&existing_file), 0o640);
    assert_eq!(mode(&existing_dir), 0o750);
}
