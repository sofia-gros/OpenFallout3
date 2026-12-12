#!/usr/bin/env python3
"""Recreate the local ci/windows-build commit on GitHub via the Git Data API.

Reads the diff between the base commit (remote main) and the local
branch commit in gitwork/, uploads each changed blob, verifies every
blob SHA and the final tree SHA against the local git object IDs,
then creates the commit and the branch ref. A second commit adds
.github/workflows/build-canon-records.yml on top and moves the ref.

No credential value is handled here. Requests carry the custom.github
surrogate through dynamic_credentials, as in the connector helper.
"""

import base64
import hashlib
import json
import subprocess
import sys
import urllib.error
import urllib.request

sys.path.insert(0, "/opt/muse/skills/custom-connector-setup/bin")
from dynamic_credentials import add_surrogate_to_request, read_response_body

REPO = "sofia-gros/OpenFallout3"
GITWORK = "/home/hatch/workspace/openfallout3/machine-verify/ci-build/gitwork"
BASE = "4cba389853f727339831f5117caabc956d9c72d9"
TARGET = "66f0b1bcb7762a6b0d8155ffcf132c9f7180b4f6"
CANON_YML = "/home/hatch/workspace/openfallout3/machine-verify/ci-records/build-canon-records.yml"
HOST = "api.github.com"
BASE_URL = "https://" + HOST


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        raise RuntimeError("redirect refused")


def api(method, path, payload=None, attempts=4):
    data = None
    if payload is not None:
        data = json.dumps(payload).encode("utf-8")
    last_exc = None
    for attempt in range(attempts):
        request = urllib.request.Request(BASE_URL + path, data=data, method=method)
        request.add_header("Accept", "application/vnd.github+json")
        request.add_header("X-GitHub-Api-Version", "2022-11-28")
        request.add_header("User-Agent", "muse-custom-github-connector")
        if data is not None:
            request.add_header("Content-Type", "application/json")
        add_surrogate_to_request(request, "custom.github", allowed_hosts=[HOST])
        opener = urllib.request.build_opener(NoRedirect())
        try:
            with opener.open(request, timeout=180) as response:
                return response.status, json.loads(
                    read_response_body(response) or b"{}")
        except urllib.error.HTTPError as exc:
            body = read_response_body(exc)
            try:
                parsed = json.loads(body or b"{}")
            except json.JSONDecodeError:
                parsed = {"raw": body.decode("utf-8", errors="replace")}
            return exc.code, parsed
        except Exception as exc:  # connection dropped, timeout, reset
            last_exc = exc
            print(f"  retry {attempt + 1}/{attempts} after error: {exc}",
                  flush=True)
            import time
            time.sleep(5 * (attempt + 1))
    raise RuntimeError(f"request failed after {attempts} attempts: "
                       f"{method} {path}: {last_exc}")


def git(*args):
    out = subprocess.run(
        ["git", "-C", GITWORK, *args], capture_output=True, check=True
    )
    return out.stdout


def main():
    # Base commit and its tree from the API (source of truth for remote).
    status, base_commit = api("GET", f"/repos/{REPO}/git/commits/{BASE}")
    if status != 200:
        print(f"FATAL: base commit fetch HTTP {status}: {base_commit}")
        return 1
    base_tree = base_commit["tree"]["sha"]
    print(f"base tree: {base_tree}")

    # Local diff inventory (NUL separated, full blob SHAs).
    raw = git("diff", "--raw", "-z", "--full-index", BASE, TARGET)
    parts = raw.split(b"\x00")
    entries = []
    i = 0
    while i < len(parts):
        header = parts[i].decode("utf-8", errors="replace")
        if not header.startswith(":"):
            i += 1
            continue
        fields = header[1:].split(" ")
        # fields: oldmode newmode oldsha newsha status
        new_mode, new_sha, status_letter = fields[1], fields[3], fields[4]
        path = parts[i + 1].decode("utf-8")
        i += 2
        if status_letter.startswith("R") or status_letter.startswith("C"):
            i += 1  # second path for rename/copy; none expected here
        entries.append((status_letter, new_mode, new_sha, path))
    print(f"changed entries: {len(entries)}")

    tree_entries = []
    for idx, (status_letter, new_mode, new_sha, path) in enumerate(entries):
        if status_letter == "D":
            tree_entries.append(
                {"path": path, "mode": new_mode, "type": "blob", "sha": None}
            )
            continue
        content = git("cat-file", "-p", f"{TARGET}:{path}")
        expected = hashlib.sha1(
            b"blob " + str(len(content)).encode("ascii") + b"\x00" + content
        ).hexdigest()
        if not expected.startswith(new_sha):
            print(f"FATAL: local blob id mismatch for {path}: "
                  f"computed={expected} diff={new_sha}")
            return 1
        s, blob = api(
            "POST",
            f"/repos/{REPO}/git/blobs",
            {"content": base64.b64encode(content).decode("ascii"),
             "encoding": "base64"},
        )
        if s not in (200, 201):
            print(f"FATAL: blob upload {path} HTTP {s}: {blob}")
            return 1
        if blob["sha"] != expected:
            print(f"FATAL: blob SHA mismatch for {path}: "
                  f"api={blob['sha']} local={expected}")
            return 1
        tree_entries.append(
            {"path": path, "mode": new_mode, "type": "blob", "sha": blob["sha"]}
        )
        if (idx + 1) % 25 == 0:
            print(f"  blobs {idx + 1}/{len(entries)}")

    status, tree = api(
        "POST", f"/repos/{REPO}/git/trees",
        {"base_tree": base_tree, "tree": tree_entries},
    )
    if status not in (200, 201):
        print(f"FATAL: tree create HTTP {status}: {tree}")
        return 1
    local_tree = git("show", "-s", "--format=%T", TARGET).decode().strip()
    print(f"tree: api={tree['sha']} local={local_tree} "
          f"match={tree['sha'] == local_tree}")
    if tree["sha"] != local_tree:
        print("FATAL: tree SHA mismatch, refusing to commit")
        return 1

    message = git("show", "-s", "--format=%B", TARGET).decode("utf-8")
    author = {
        "name": "OpenFallout3 CI lane",
        "email": "ci-build@local",
        "date": "2026-12-11T02:36:51+00:00",
    }
    status, commit = api(
        "POST", f"/repos/{REPO}/git/commits",
        {"message": message, "tree": tree["sha"], "parents": [BASE],
         "author": author, "committer": author},
    )
    if status not in (200, 201):
        print(f"FATAL: commit create HTTP {status}: {commit}")
        return 1
    new_commit = commit["sha"]
    print(f"commit: api={new_commit} local={TARGET} "
          f"identical={new_commit == TARGET}")

    status, existing = api(
        "GET", f"/repos/{REPO}/git/ref/heads/ci/windows-build")
    if status == 200 and existing["object"]["sha"] == new_commit:
        print(f"ref already at {new_commit}, skipping create")
        ref = existing
    else:
        status, ref = api(
            "POST", f"/repos/{REPO}/git/refs",
            {"ref": "refs/heads/ci/windows-build", "sha": new_commit},
        )
        if status not in (200, 201):
            print(f"FATAL: ref create HTTP {status}: {ref}")
            return 1
        print(f"ref created: {ref['ref']} -> {ref['object']['sha']}")

    # Second commit: add build-canon-records.yml.
    with open(CANON_YML, "rb") as fh:
        yml = fh.read()
    status, blob = api(
        "POST", f"/repos/{REPO}/git/blobs",
        {"content": base64.b64encode(yml).decode("ascii"),
         "encoding": "base64"},
    )
    if status not in (200, 201):
        print(f"FATAL: canon blob HTTP {status}: {blob}")
        return 1
    status, tree2 = api(
        "POST", f"/repos/{REPO}/git/trees",
        {"base_tree": tree["sha"],
         "tree": [{"path": ".github/workflows/build-canon-records.yml",
                   "mode": "100644", "type": "blob", "sha": blob["sha"]}]},
    )
    if status not in (200, 201):
        print(f"FATAL: canon tree HTTP {status}: {tree2}")
        return 1
    status, commit2 = api(
        "POST", f"/repos/{REPO}/git/commits",
        {"message": "ci: add canon records workflow (build-canon-records.yml)",
         "tree": tree2["sha"], "parents": [new_commit]},
    )
    if status not in (200, 201):
        print(f"FATAL: canon commit HTTP {status}: {commit2}")
        return 1
    status, ref2 = api(
        "PATCH", f"/repos/{REPO}/git/refs/heads/ci/windows-build",
        {"sha": commit2["sha"], "force": False},
    )
    if status != 200:
        print(f"FATAL: ref update HTTP {status}: {ref2}")
        return 1
    print(f"ref updated: {ref2['ref']} -> {ref2['object']['sha']}")
    print(json.dumps({
        "branch": "ci/windows-build",
        "commit1": new_commit,
        "commit1_matches_local": new_commit == TARGET,
        "commit2": commit2["sha"],
        "tree1": tree["sha"],
        "tree2": tree2["sha"],
    }))
    return 0


if __name__ == "__main__":
    sys.exit(main())
