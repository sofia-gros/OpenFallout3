#!/usr/bin/env python3
"""Push a local directory tree to the ci/windows-build branch via the
Git Data API (custom.github surrogate; no credential value handled).

Usage: push_tree.py <local_root> <repo_prefix> <message_file>
Every file under <local_root> is written to <repo_prefix>/<relpath>.
Files currently on the branch under <repo_prefix> that are absent
locally are deleted.  The ref move retries on a stale head: blobs are
content-addressed and reused, tree/commit are rebuilt on the fresh
base.

Also pushes the batch-2 workflow file when present at
ci-records/build-canon-records.yml (pass --workflow to include it).
"""
import base64
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.request

sys.path.insert(0, "/opt/muse/skills/custom-connector-setup/bin")
from dynamic_credentials import add_surrogate_to_request, read_response_body

REPO = "sofia-gros/OpenFallout3"
BRANCH = "ci/windows-build"
HOST = "api.github.com"
BASE_URL = "https://" + HOST


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        raise RuntimeError("redirect refused")


def api(method, path, payload=None, attempts=4):
    data = json.dumps(payload).encode("utf-8") if payload is not None else None
    last_exc = None
    for attempt in range(attempts):
        request = urllib.request.Request(BASE_URL + path, data=data,
                                         method=method)
        request.add_header("Accept", "application/vnd.github+json")
        request.add_header("X-GitHub-Api-Version", "2022-11-28")
        request.add_header("User-Agent", "muse-custom-github-connector")
        if data is not None:
            request.add_header("Content-Type", "application/json")
        add_surrogate_to_request(request, "custom.github",
                                 allowed_hosts=[HOST])
        opener = urllib.request.build_opener(NoRedirect())
        try:
            with opener.open(request, timeout=300) as response:
                return response.status, json.loads(
                    read_response_body(response) or b"{}")
        except urllib.error.HTTPError as exc:
            body = read_response_body(exc)
            try:
                parsed = json.loads(body or b"{}")
            except json.JSONDecodeError:
                parsed = {"raw": body.decode("utf-8", errors="replace")}
            return exc.code, parsed
        except Exception as exc:
            last_exc = exc
            print("  retry %d/%d after error: %s"
                  % (attempt + 1, attempts, exc), flush=True)
            time.sleep(5 * (attempt + 1))
    raise RuntimeError("request failed after %d attempts: %s %s: %s"
                       % (attempts, method, path, last_exc))


def blob_id(content):
    return hashlib.sha1(b"blob " + str(len(content)).encode("ascii")
                        + b"\x00" + content).hexdigest()


def list_tree(tree_sha, prefix):
    """All blob paths under prefix in the given tree (recursive)."""
    out = []
    status, tree = api("GET", "/repos/%s/git/trees/%s?recursive=1"
                       % (REPO, tree_sha))
    if status != 200:
        raise RuntimeError("tree list HTTP %s" % status)
    for e in tree["tree"]:
        if e["type"] == "blob" and e["path"].startswith(prefix):
            out.append(e["path"])
    if tree.get("truncated"):
        raise RuntimeError("tree listing truncated")
    return out


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    with_workflow = "--workflow" in sys.argv
    local_root, prefix, msg_file = args[0], args[1], args[2]
    message = open(msg_file).read()
    files = []
    for root, _dirs, names in os.walk(local_root):
        for name in sorted(names):
            lp = os.path.join(root, name)
            rp = prefix + "/" + os.path.relpath(lp, local_root).replace(
                os.sep, "/")
            files.append((rp, lp))
    if with_workflow:
        yml = os.path.expanduser(
            "~/workspace/openfallout3/machine-verify/ci-records/"
            "build-canon-records.yml")
        files.append((".github/workflows/build-canon-records.yml", yml))
    print("files to push: %d under %s" % (len(files), prefix))

    blob_sha = {}
    for rp, lp in files:
        content = open(lp, "rb").read()
        expected = blob_id(content)
        s, blob = api("POST", "/repos/%s/git/blobs" % REPO,
                      {"content": base64.b64encode(content).decode("ascii"),
                       "encoding": "base64"})
        if s not in (200, 201):
            print("FATAL: blob upload %s HTTP %s: %s" % (rp, s, blob))
            return 1
        if blob["sha"] != expected:
            print("FATAL: blob SHA mismatch %s" % rp)
            return 1
        blob_sha[rp] = blob["sha"]
    print("blobs uploaded: %d" % len(blob_sha))

    author = {"name": "OpenFallout3 CI lane", "email": "ci-records@local",
              "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    for attempt in range(6):
        status, ref = api("GET", "/repos/%s/git/ref/heads/%s"
                          % (REPO, BRANCH))
        if status != 200:
            print("FATAL: ref fetch HTTP %s" % status)
            return 1
        head = ref["object"]["sha"]
        status, commit = api("GET", "/repos/%s/git/commits/%s"
                             % (REPO, head))
        base_tree = commit["tree"]["sha"]
        existing = set(list_tree(base_tree, prefix + "/"))
        entries = []
        for rp, sha in sorted(blob_sha.items()):
            entries.append({"path": rp, "mode": "100644",
                            "type": "blob", "sha": sha})
        for rp in sorted(existing - set(blob_sha)):
            entries.append({"path": rp, "mode": "100644",
                            "type": "blob", "sha": None})
        status, tree = api("POST", "/repos/%s/git/trees" % REPO,
                           {"base_tree": base_tree, "tree": entries})
        if status not in (200, 201):
            print("FATAL: tree create HTTP %s: %s" % (status, tree))
            return 1
        status, new_commit = api(
            "POST", "/repos/%s/git/commits" % REPO,
            {"message": message, "tree": tree["sha"], "parents": [head],
             "author": author, "committer": author})
        if status not in (200, 201):
            print("FATAL: commit create HTTP %s" % status)
            return 1
        status, moved = api("PATCH", "/repos/%s/git/refs/heads/%s"
                            % (REPO, BRANCH),
                            {"sha": new_commit["sha"], "force": False})
        if status in (200, 201):
            print("ref moved: %s -> %s (attempt %d)"
                  % (head, new_commit["sha"], attempt + 1))
            return 0
        print("ref move HTTP %s (stale head?), retrying: %s"
              % (status, moved))
        time.sleep(10)
    print("FATAL: ref move failed after retries")
    return 1


if __name__ == "__main__":
    sys.exit(main())
