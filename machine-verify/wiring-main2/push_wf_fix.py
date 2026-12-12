#!/usr/bin/env python3
"""Push the build-windows.yml retrigger fix to ci/windows-build.

Single-file commit via the Git Data API: add 'records-out/**' to
build-windows' paths-ignore and '[skip ci]' to its write-back commit
message, so result write-back commits can never retrigger workflows.
Aborts without retry on HTTP 403/429. No credential value is handled
here; requests carry the custom.github surrogate.
"""

import base64
import hashlib
import json
import sys
import time
import urllib.error
import urllib.request

sys.path.insert(0, "/opt/muse/skills/custom-connector-setup/bin")
from dynamic_credentials import add_surrogate_to_request, read_response_body

REPO = "sofia-gros/OpenFallout3"
BRANCH = "ci/windows-build"
PATH = ".github/workflows/build-windows.yml"
LOCAL_FILE = "/tmp/wf-build-windows-fixed.yml"
HOST = "api.github.com"
BASE_URL = "https://" + HOST


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        raise RuntimeError("redirect refused")


def api(method, path, payload=None):
    data = None
    if payload is not None:
        data = json.dumps(payload).encode("utf-8")
    request = urllib.request.Request(BASE_URL + path, data=data,
                                     method=method)
    request.add_header("Accept", "application/vnd.github+json")
    request.add_header("X-GitHub-Api-Version", "2022-11-28")
    request.add_header("User-Agent", "muse-custom-github-connector")
    if data is not None:
        request.add_header("Content-Type", "application/json")
    add_surrogate_to_request(request, "custom.github", allowed_hosts=[HOST])
    opener = urllib.request.build_opener(NoRedirect())
    try:
        with opener.open(request, timeout=120) as response:
            return response.status, json.loads(
                read_response_body(response) or b"{}")
    except urllib.error.HTTPError as exc:
        body = read_response_body(exc)
        try:
            parsed = json.loads(body or b"{}")
        except json.JSONDecodeError:
            parsed = {"raw": body.decode("utf-8", errors="replace")}
        return exc.code, parsed


def main():
    with open(LOCAL_FILE, "rb") as fh:
        content = fh.read()
    expect = hashlib.sha1(
        b"blob " + str(len(content)).encode("ascii") + b"\x00" + content
    ).hexdigest()

    status, ref = api("GET", f"/repos/{REPO}/git/ref/heads/{BRANCH}")
    if status != 200:
        print(f"FATAL: ref fetch HTTP {status}: {ref}")
        return 1
    head = ref["object"]["sha"]
    print(f"branch head: {head}")
    status, commit = api("GET", f"/repos/{REPO}/git/commits/{head}")
    if status != 200:
        print(f"FATAL: commit fetch HTTP {status}")
        return 1
    base_tree = commit["tree"]["sha"]
    print(f"base tree: {base_tree}")

    status, blob = api("POST", f"/repos/{REPO}/git/blobs",
                       {"content": base64.b64encode(content).decode("ascii"),
                        "encoding": "base64"})
    if status not in (200, 201) or blob.get("sha") != expect:
        print(f"FATAL: blob upload HTTP {status}: {blob}")
        return 1
    print(f"blob: {expect}")

    status, new_tree = api(
        "POST", f"/repos/{REPO}/git/trees",
        {"base_tree": base_tree,
         "tree": [{"path": PATH, "mode": "100644", "type": "blob",
                   "sha": expect}]})
    if status not in (200, 201):
        print(f"FATAL: tree create HTTP {status}: {new_tree}")
        return 1
    print(f"new tree: {new_tree['sha']}")

    author = {"name": "OpenFallout3 wiring lane",
              "email": "wiring@local",
              "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    status, new_commit = api(
        "POST", f"/repos/{REPO}/git/commits",
        {"message": "ci: stop write-back commits from retriggering "
                    "workflows (paths-ignore records-out/**, [skip ci] "
                    "on build-windows write-back)",
         "tree": new_tree["sha"], "parents": [head],
         "author": author, "committer": author})
    if status not in (200, 201):
        print(f"FATAL: commit create HTTP {status}: {new_commit}")
        return 1
    print(f"new commit: {new_commit['sha']}")

    status, moved = api("PATCH", f"/repos/{REPO}/git/refs/heads/{BRANCH}",
                        {"sha": new_commit["sha"], "force": False})
    if status != 200:
        print(f"FATAL: ref update HTTP {status}: {moved}")
        return 1
    print(f"ref moved: {BRANCH} -> {new_commit['sha']}")
    with open("/tmp/wf_fix_result.json", "w") as fh:
        json.dump({"commit": new_commit["sha"], "tree": new_tree["sha"],
                   "blob": expect}, fh)
    return 0


if __name__ == "__main__":
    sys.exit(main())
