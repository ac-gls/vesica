#!/usr/bin/env bash
# Guard the release workflow's publication gate: verification must run against a private
# draft candidate, and only successful matrix verification may make that release public.
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
python3 - "$ROOT/.github/workflows/release.yml" <<'PY'
import re
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text()

assert "group: ${{ github.workflow }}-${{ github.ref }}" in workflow, "release runs for the same tag must share a workflow/ref concurrency group"
assert re.search(r"(?m)^  cancel-in-progress: false\s*$", workflow), "new tag runs must not cancel an in-progress release"


def job(name):
    match = re.search(
        rf"(?ms)^  {re.escape(name)}:\n(.*?)(?=^  [a-zA-Z0-9_-]+:\n|\Z)",
        workflow,
    )
    assert match, f"missing {name} job"
    return match.group(1)


draft = job("stage-draft")
verify = job("verify")
publish = job("publish")

assert re.search(r"(?m)^    needs: build\s*$", draft), "draft must wait for the artifact build"
assert "releases" in draft and "per_page=100" in draft and "select(.tag_name == $tag)" in draft, "staging must search the releases collection because get-by-tag omits drafts"
assert "find_release" in draft and "if release_json=$(find_release" in draft, "staging retries must find and validate an existing draft"
assert ".draft == true" in draft and ".name == $title" in draft, "staging must reject non-draft or unexpected existing releases"
assert "gh release create" in draft and "--draft" in draft, "candidate release must be created as a draft"
assert "gh release upload" in draft and "--clobber" in draft, "retry must repair partial draft asset uploads"
lookup_if = draft.index("if release_json=")
lookup_done = draft.index("\n          fi", lookup_if)
assert draft.index("gh release upload", lookup_done) > lookup_done, "create and retry paths must converge on idempotent asset upload"
assert "[.assets[].name]" in draft, "staging must reject unexpected draft assets"
assert "gh release download" in draft and "cmp -s" in draft, "staging must validate the exact assets attached to the draft"
assert "sha256sum -c SHA256SUMS" in draft, "staging must validate draft asset checksums"
assert re.search(r"(?m)^    permissions:\s*$", verify) and re.search(r"(?m)^      contents: read\s*$", verify), "verification must retain read-only repository access"
assert "actions/download-artifact@v4" in verify, "verification must use the exact build artifact instead of reading a private draft"
assert re.search(r"(?m)^          name: release\s*$", verify), "verification must download the built release artifact"
assert re.search(r"(?m)^          path: dist\s*$", verify), "verification must place release assets beside the checksum manifest"
assert "gh release download" not in verify, "read-only verification must not depend on draft-release visibility"
assert "--from-file" in verify, "bootstrap must install the candidate without public release URLs"
assert verify.index("actions/download-artifact@v4") < verify.index("--from-file"), "bootstrap must use the downloaded build artifact"
assert verify.index("--from-file") < verify.index("tests/lifecycle-linux.sh"), "S7/S8 must exercise the bootstrapped release candidate"
assert re.search(r"(?m)^    needs: stage-draft\s*$", verify), "verification must wait for draft staging"
assert "os: [ubuntu-24.04, ubuntu-22.04]" in verify, "both supported Ubuntu releases must verify the candidate"
assert "tests/lifecycle-linux.sh" in verify, "S7/S8 lifecycle verification must remain enabled"
assert re.search(r"(?m)^    needs: verify\s*$", publish), "public publication must wait for all verification legs"
assert "actions/download-artifact@v4" in publish, "publication must compare against the exact build artifact"
assert re.search(r"(?m)^          name: release\s*$", publish), "publication must download the verified artifact"
assert "gh release download" in publish and "--pattern SHA256SUMS" in publish, "publication must re-fetch the draft assets"
assert "releases" in publish and "per_page=100" in publish and "select(.tag_name == $tag)" in publish, "publication must find drafts through the releases collection"
assert "[.assets[].name]" in publish and ".draft == true" in publish, "publication must confirm the draft and exact asset set"
assert "cmp -s" in publish and "sha256sum -c SHA256SUMS" in publish, "publication must revalidate draft bytes and checksum"
patch_at = publish.index("gh api --method PATCH")
for check in ("gh release download", "cmp -s", "sha256sum -c SHA256SUMS"):
    assert publish.index(check) < patch_at, f"{check} must run immediately before public promotion"
assert 'cmp -s "dist/$asset" "$candidate_check/$asset"' in publish, "publication must compare the downloaded release tarball with the build artifact"
assert 'cmp -s dist/SHA256SUMS "$candidate_check/SHA256SUMS"' in publish, "publication must compare the downloaded manifest with the build artifact"
checksum_check = '(cd "$candidate_check" && sha256sum -c SHA256SUMS)'
checksum_at = publish.index(checksum_check)
post_checksum = publish[checksum_at + len(checksum_check):patch_at]
assert "gh api --method" not in post_checksum and "gh release upload" not in post_checksum, "no release mutation may occur between final validation and PATCH"
tag_check = '[[ "$tag_commit" == "$GITHUB_SHA" ]]'
tag_at = publish.index(tag_check)
commands_after_tag_check = [line.strip() for line in publish[tag_at:].splitlines() if line.strip() and not line.strip().startswith("#")]
assert commands_after_tag_check[0].startswith(tag_check) and commands_after_tag_check[-1].startswith("gh api --method PATCH") and len(commands_after_tag_check) == 2, "PATCH must directly follow the current-tag commit assertion"
assert 'vesica-source-commit:${GITHUB_SHA}' in draft and '(.body | contains($commit_marker))' in draft, "draft reuse must reject a different tag commit"
assert '(.body | contains($commit_marker))' in publish, "publication must reject a draft created for a different commit"
assert 'git/ref/tags/$GITHUB_REF_NAME' in draft and '[[ "$tag_commit" == "$GITHUB_SHA" ]]' in draft, "staging must bind the candidate to the pushed tag commit"
assert 'git/ref/tags/$GITHUB_REF_NAME' in publish and '[[ "$tag_commit" == "$GITHUB_SHA" ]]' in publish, "publication must reject a tag moved after verification"
assert ".draft == true" in publish and "-F draft=false" in publish, "only the verified draft may be made public"
assert "gh release create" not in publish, "publication must promote the verified draft, not create an exposed release"
print("release workflow gate tests passed (draft -> candidate bootstrap/S7/S8 -> public release)")
PY
