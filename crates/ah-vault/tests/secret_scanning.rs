use ah_vault::{scan_personal_vault_report, scan_report, scan_secrets};

#[test]
fn personal_scan_excludes_top_level_team_but_scans_personal_files() {
    let root = tempfile::tempdir().unwrap();
    let team = root.path().join("Team");
    std::fs::create_dir_all(&team).unwrap();
    let marker = format!("ghp_{}", "A".repeat(36));
    std::fs::write(team.join("shared.md"), &marker).unwrap();
    let personal = root.path().join("Inbox/private.md");
    std::fs::create_dir_all(personal.parent().unwrap()).unwrap();
    std::fs::write(&personal, &marker).unwrap();

    let report = scan_personal_vault_report(root.path()).unwrap();

    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].path, personal);
    assert_eq!(report.findings[0].line, 1);
}

#[test]
fn shared_secret_scan_still_includes_a_top_level_team_directory() {
    let root = tempfile::tempdir().unwrap();
    let team = root.path().join("Team");
    std::fs::create_dir_all(&team).unwrap();
    let marker = format!("ghp_{}", "B".repeat(36));
    let shared = team.join("shared.md");
    std::fs::write(&shared, &marker).unwrap();

    let report = scan_report(root.path()).unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].path, shared);
    assert_eq!(report.findings[0].line, 1);

    let findings = scan_secrets(root.path()).unwrap();
    assert_eq!(findings, report.findings);
}
