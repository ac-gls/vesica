# Vesica home-pilot record template

> **Template only—not an approval or authorization.** This file is public because it is in the `ac-gls/vesica` repository. Do not enter names, home paths, machine identifiers, organization-specific details, customer data, logs, or private evidence here. Copy it to an access-controlled private location approved by the machine owner and pilot owner, and complete the private copy there. Until every gate is reviewed and separately approved, use only disposable roots.

Use one record per proposed pilot. Keep the record private and make it available only to the machine owner, the explicitly delegated release approver, the product/architecture owner, the pilot operator, and other reviewers approved by them. Do not create or run against a real home while any required field or gate is pending.

## 1. Proposal (complete privately)

- Private record ID / storage reference:
- Status: `proposed` / `blocked` / `approved-for-one-run` / `complete` / `aborted`
- Pilot purpose and specific question being tested:
- Proposed date/time and time zone:
- Operator identity/contact (private):
- Machine owner identity/contact (private):
- Machine identity and OS/architecture (private; avoid recording unnecessary serials):
- Explicitly authorized home/root scope (private, exact path):
- Data types and systems in scope:
- Explicit exclusions (other users, customers, tenants, repositories, credentials, services):
- Network access and external services expected:
- Why a disposable trial cannot answer the question:

## 2. Exact candidate identity and evidence

- Product: Vesica CLI
- Published version/tag: `v0.1.0-alpha.7`
- Release URL: https://github.com/ac-gls/vesica/releases/tag/v0.1.0-alpha.7
- Tag commit: `5ed92486ad894c187e6b380d3f72705f726172e5`
- Tag-triggered candidate workflow: https://github.com/ac-gls/vesica/actions/runs/48140921311
- Release artifact: `vesica-v0.1.0-alpha.7-x86_64-linux.tar.gz`
- Published SHA256SUMS entry: `a2718ca1acee8781eb03d370eddf3dde1a26847f30451d3aed02367c9f9868ca  vesica-v0.1.0-alpha.7-x86_64-linux.tar.gz`
- Verify tag still peels to the exact commit and release asset checksum/version before any use: ☐
- Confirm both candidate-verification legs (Ubuntu 22.04 and 24.04) passed in the linked workflow: ☐
- Delegated release approver accepts this exact candidate and evidence (private identity, date, decision, rationale):

The CI candidate lifecycle is disposable-home evidence, not proof of real-home safety. The release does not itself authorize this pilot. If the tag or artifact differs, stop and prepare a new private review; do not substitute another build.

## 3. Product/architecture owner integration-scope decision

Known limitations of alpha.7:

- Private shared Team-home bootstrap is not implemented.
- Foundry/Herdr integration and intended-runtime permissions/inference are incomplete or unverified.
- Windows/WSL interoperability and live harness integration are not established by the release candidate checks.

Private owner disposition (do not put identities or sensitive details in this repository copy):

- Exact requested pilot scenario and required integrations:
- Do the gaps above block that scenario? For each: `blocking` / `out of scope with controls` / `resolved with evidence`:
- Approved exclusions and compensating controls:
- Required additional evidence and reviewer:
- Product/architecture owner decision, rationale, date, and private record reference:

No agent or implementation author may fill this section as an approval on the owner's behalf.

## 4. Scope, safeguards, and stop conditions

- One named operator and one owner-observed native Linux x86_64 machine only:
- One pinned published tag only:
- No `sudo`, unattended execution, bulk operation, production/customer data, or unrelated repositories:
- Exact planned commands and arguments (reviewed privately; initially read-only/dry-run):
- Expected filesystem/configuration changes:
- Files/locations that must not change:
- Required pre-run backup and how its integrity/restore are checked:
- Credentials/secrets excluded, and how accidental exposure is prevented:
- Network/provider boundary and outbound access:
- Monitoring/observer and communication/stop channel:
- Stop immediately on unexpected plan, path, permission, network, integration behavior, warning, partial state, or recovery/rollback diagnostic:
- Maximum run duration and action count:
- No follow-on actions without a fresh review/approval:

## 5. Recovery and rollback plan (complete and test privately first)

Vesica documents best-effort returned-error recovery, not general crash/power-loss durability or rollback of arbitrary candidate-process writes. Do not assume rollback is complete because a command returned nonzero. Preserve journals and backups for owner-led review.

- Named recovery owner and contact:
- Exact in-scope paths and pre-run metadata/hash inventory (store privately):
- Backup destination on an independent, access-controlled medium:
- Backup procedure, integrity check, and witnessed restore rehearsal result:
- Application-specific stop/process-termination steps:
- Evidence and machine state to preserve on interruption:
- Recovery journal/backup locations (private), and who may inspect them:
- Stepwise restore order, verification at each step, and owner decision points:
- Handling of changed/conflicting/unrecognized files—preserve and escalate, never overwrite blindly:
- Credential/token revocation/rotation steps if exposure is suspected:
- Rollback success criteria (restore exact agreed baseline; verify hashes/permissions/ownership as appropriate):
- Rollback failure response and escalation/contact path:
- Recovery limitations accepted by the machine owner and delegated release approver:

**No real-home operation may begin without a complete recovery plan, an independently verified backup, and explicit owner acceptance of these limits.**

## 6. Separate approvals (private record only)

These approvals are distinct. A single checkbox or one person's combined statement must not stand in for another person's authority.

### Machine owner

- Identity and authority verified privately:
- Exact machine and authorized scope reviewed:
- Backup/recovery and rollback plan reviewed and accepted:
- Explicit decision: `approved for this one bounded run` / `denied` / `changes required`:
- Conditions, date/time, and private record reference:

### Delegated release approver (not the implementation author)

- Identity and delegation from project/release owner verified in an owner-controlled private roster/record:
- Exact version/tag/commit/artifact/checksum and successful tag-triggered evidence reviewed:
- Explicit decision: `approved for this one bounded run` / `denied` / `changes required`:
- Conditions, date/time, and private record reference:

### Product/architecture owner

- Identity and authority verified privately:
- Integration gap disposition and scope reviewed:
- Explicit decision and rationale:
- Conditions, date/time, and private record reference:

### Pilot operator

- Understands the prototype limitations, scope, stop conditions, evidence handling, and recovery instructions:
- Explicit agreement, date/time, and private record reference:

**Approval rule:** all required approvals must be explicit, independent, current, and refer to the same version, tag commit, machine, scope, and recovery plan. Any material change invalidates prior approval and requires fresh review. Approval is limited to one bounded run and creates no general authorization.

## 7. Run log and outcome (private)

- Pre-run gate review time and participants:
- Actual candidate identity/checksum rechecked:
- Actual commands, start/end time, and operator:
- Observed outcomes and changes, without copying secrets:
- Any deviation, stop condition, warning, error, or recovery evidence:
- Was rollback required? Steps/result/verification:
- Final machine/home state and owner verification:
- Data retention/deletion decision and evidence:
- Incident/escalation reference if needed:
- Post-run owner review and lessons:
- Closeout decision and date:

## 8. Public-safe status

If the project needs a public status, record only a non-identifying opaque reference and a coarse state such as “private review pending” or “closed.” Do not expose approver identities, private record location, machine/home details, pilot scenario, logs, or outcome.
