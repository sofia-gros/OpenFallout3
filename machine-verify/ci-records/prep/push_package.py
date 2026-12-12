#!/usr/bin/env python3
"""Push the canon-records prep package + fixed workflow to the
ci/windows-build branch via the Git Data API, on top of the branch's
current head.  Blobs and the tree are verified against locally
computed git object IDs before the ref is moved.

No credential value is handled here; requests carry the
custom.github surrogate via dynamic_credentials.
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
HERE = os.path.dirname(os.path.abspath(__file__))
PKG = os.path.join(HERE, "package", "canon-records")
YML = os.path.join(HERE, "..", "build-canon-records.yml")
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


def main():
    status, ref = api("GET", "/repos/%s/git/ref/heads/%s"
                      % (REPO, BRANCH))
    if status != 200:
        print("FATAL: ref fetch HTTP %s: %s" % (status, ref))
        return 1
    head = ref["object"]["sha"]
    status, commit = api("GET", "/repos/%s/git/commits/%s"
                         % (REPO, head))
    if status != 200:
        print("FATAL: head commit fetch HTTP %s" % status)
        return 1
    base_tree = commit["tree"]["sha"]
    print("head=%s base_tree=%s" % (head, base_tree))

    files = []  # (repo_path, local_path)
    for root, _dirs, names in os.walk(PKG):
        for name in sorted(names):
            lp = os.path.join(root, name)
            rp = os.path.relpath(lp, os.path.join(HERE, "package"))
            files.append((rp.replace(os.sep, "/"), lp))
    files.append((".github/workflows/build-canon-records.yml", YML))
    print("files to push: %d" % len(files))

    tree_entries = []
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
            print("FATAL: blob SHA mismatch %s api=%s local=%s"
                  % (rp, blob["sha"], expected))
            return 1
        tree_entries.append({"path": rp, "mode": "100644",
                             "type": "blob", "sha": blob["sha"]})
        print("  blob ok %s %d bytes" % (rp, len(content)))

    status, tree = api("POST", "/repos/%s/git/trees" % REPO,
                       {"base_tree": base_tree, "tree": tree_entries})
    if status not in (200, 201):
        print("FATAL: tree create HTTP %s: %s" % (status, tree))
        return 1
    print("new tree: %s" % tree["sha"])

    author = {"name": "OpenFallout3 CI lane", "email": "ci-records@local",
              "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    message = ("canon-records: prep package for batch 1 (20 VAs) + "
               "workflow fixes\n\n"
               "- F3_DECOMP_REF: full SHA (short SHA fails git fetch "
               "with 'couldn't find remote ref'; diagnosed from run "
               "48704815382)\n"
               "- job package: units/casemeta/cases/driver for "
               "src_f3staging_f3blk_00460000_o2_cpp, generated on the VM "
               "with the calib-tl chain (regen -> analysis -> casegen "
               "-> gendriver); undname text synthesized by "
               "tools/demangle_synth.py (verified against the "
               "calibration pilot's dbghelp output and demangle2 "
               "stack-byte counts)\n"
               "- stubs.cmd resolves SET placeholders and gb_tables "
               "in-job against the real stubmap; results and logs are "
               "committed back to ci/canon-records-out for retrieval\n")
    status, new_commit = api("POST", "/repos/%s/git/commits" % REPO,
                             {"message": message, "tree": tree["sha"],
                              "parents": [head], "author": author,
                              "committer": author})
    if status not in (200, 201):
        print("FATAL: commit create HTTP %s: %s" % (status, new_commit))
        return 1
    print("new commit: %s" % new_commit["sha"])

    status, moved = api("PATCH", "/repos/%s/git/refs/heads/%s"
                        % (REPO, BRANCH),
                        {"sha": new_commit["sha"], "force": False})
    if status not in (200, 201):
        print("FATAL: ref move HTTP %s: %s" % (status, moved))
        return 1
    print("ref moved: %s -> %s" % (head, new_commit["sha"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
