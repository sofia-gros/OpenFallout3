#!/usr/bin/env python3
"""Push the wiring-main2 tree changes to ci/windows-build via the Git Data API.

Scope: only paths under crates/fo3_spine/ and crates/fo3_generated/ are
synced. Changed/new blobs are uploaded (verified uploads are cached in
push_cache.json and never re-uploaded), then the tree is assembled
hierarchically: each directory under the scope becomes its own tree
object, created bottom-up. The one huge directory
(crates/fo3_generated/src/mods, ~2.7k entries) is built by chaining
chunked tree creations through base_tree so no single request is large
(the previous single-shot tree creation for ~2.7k entries drew HTTP 502
from GitHub twice). Every locally computed tree SHA is checked against
the SHA GitHub returns. Finally the crates tree and the root tree are
patched with single-entry base_tree updates, a commit is created on top
of the branch head, the ref is moved, and the remote tree is verified
against the local tree.

Rate-limit discipline: HTTP 403 / 429 aborts the run immediately with
no retry. 5xx on idempotent tree creation is retried a bounded number
of times. No credential value is handled here; requests carry the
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
LOCAL = "/home/hatch/workspace/openfallout3/machine-verify/wiring-main2/tree"
SCOPE_ROOTS = ("crates/fo3_spine", "crates/fo3_generated")
SCOPES = tuple(r + "/" for r in SCOPE_ROOTS)
HOST = "api.github.com"
BASE_URL = "https://" + HOST
CHUNK = 200  # max entries per tree-creation request


class RateLimited(Exception):
    pass


def api(method, path, payload=None, attempts=4, retry_5xx=False):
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
            if exc.code in (403, 429):
                raise RateLimited(f"HTTP {exc.code} on {method} {path}: "
                                  f"{parsed}")
            if retry_5xx and 500 <= exc.code < 600 and attempt < attempts - 1:
                print(f"  retry {attempt + 1}/{attempts} after HTTP "
                      f"{exc.code}: {method} {path}", flush=True)
                time.sleep(5 * (attempt + 1))
                continue
            return exc.code, parsed
        except Exception as exc:
            last_exc = exc
            print(f"  retry {attempt + 1}/{attempts} after error: {exc}",
                  flush=True)
            time.sleep(5 * (attempt + 1))
    raise RuntimeError(f"request failed after {attempts} attempts: "
                       f"{method} {path}: {last_exc}")


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        raise RuntimeError("redirect refused")


def blob_sha(content: bytes) -> str:
    return hashlib.sha1(
        b"blob " + str(len(content)).encode("ascii") + b"\x00" + content
    ).hexdigest()


def tree_sha(entries):
    """entries: list of (mode_str, name, sha_hex, is_tree). Git sorts tree
    entries by name, with directories compared as name + '/'."""
    def sort_key(e):
        return e[1] + ("/" if e[3] else "")
    body = b""
    for mode, name, sha, _is_tree in sorted(entries, key=sort_key):
        body += (mode.encode("ascii") + b" " + name.encode("utf-8") +
                 b"\x00" + bytes.fromhex(sha))
    return hashlib.sha1(
        b"tree " + str(len(body)).encode("ascii") + b"\x00" + body
    ).hexdigest()


class DirNode:
    __slots__ = ("files", "dirs", "sha")

    def __init__(self):
        self.files = {}  # name -> blob sha
        self.dirs = {}   # name -> DirNode
        self.sha = None


def build_local_tree(local):
    """local: relpath -> blob sha. Returns {scope_root: DirNode} with
    .sha computed bottom-up for every directory."""
    roots = {}
    for root in SCOPE_ROOTS:
        roots[root] = DirNode()
    for path, sha in local.items():
        for root in SCOPE_ROOTS:
            if path.startswith(root + "/"):
                rel = path[len(root) + 1:]
                break
        else:
            continue
        node = roots[root]
        parts = rel.split("/")
        for part in parts[:-1]:
            node = node.dirs.setdefault(part, DirNode())
        node.files[parts[-1]] = sha

    def compute(node):
        entries = []
        for name, sha in node.files.items():
            entries.append(("100644", name, sha, False))
        for name, child in node.dirs.items():
            entries.append(("40000", name, compute(child), True))
        node.sha = tree_sha(entries)
        return node.sha

    for node in roots.values():
        compute(node)
    return roots


def create_tree_for_dir(node, path, remote_trees):
    """Create (or reuse) the GitHub tree object for one directory.
    Returns its SHA, verified against the locally computed SHA."""
    if remote_trees.get(path) == node.sha:
        print(f"  tree reuse {path} {node.sha[:12]}", flush=True)
        return node.sha
    entries = []
    for name, sha in sorted(node.files.items()):
        entries.append({"path": name, "mode": "100644", "type": "blob",
                        "sha": sha})
    for name, child in sorted(node.dirs.items()):
        entries.append({"path": name, "mode": "040000", "type": "tree",
                        "sha": child.sha})
    base = None
    result = None
    for i in range(0, len(entries), CHUNK):
        payload = {"tree": entries[i:i + CHUNK]}
        if base is not None:
            payload["base_tree"] = base
        status, created = api("POST", f"/repos/{REPO}/git/trees", payload,
                              retry_5xx=True)
        if status not in (200, 201):
            raise RuntimeError(f"tree create {path} chunk {i}: "
                               f"HTTP {status}: {created}")
        base = created["sha"]
        result = created["sha"]
    if result != node.sha:
        raise RuntimeError(f"tree sha mismatch for {path}: github "
                           f"{result} != local {node.sha}")
    print(f"  tree created {path} {result[:12]} "
          f"({len(entries)} entries)", flush=True)
    return result


def create_dirs_bottom_up(node, path, remote_trees):
    for name, child in sorted(node.dirs.items()):
        create_dirs_bottom_up(child, f"{path}/{name}", remote_trees)
    create_tree_for_dir(node, path, remote_trees)


def main():
    status, ref = api("GET", f"/repos/{REPO}/git/ref/heads/{BRANCH}")
    if status != 200:
        print(f"FATAL: ref fetch HTTP {status}: {ref}")
        return 1
    head = ref["object"]["sha"]
    print(f"branch head: {head}", flush=True)
    status, commit = api("GET", f"/repos/{REPO}/git/commits/{head}")
    if status != 200:
        print(f"FATAL: commit fetch HTTP {status}")
        return 1
    base_tree = commit["tree"]["sha"]
    print(f"base tree: {base_tree}", flush=True)

    status, tree = api("GET",
                       f"/repos/{REPO}/git/trees/{base_tree}?recursive=1")
    if status != 200 or tree.get("truncated"):
        print(f"FATAL: tree fetch HTTP {status} "
              f"truncated={tree.get('truncated')}")
        return 1
    remote = {}
    remote_trees = {}
    crates_tree_sha = None
    for e in tree["tree"]:
        if e["type"] == "blob" and e["path"].startswith(SCOPES):
            remote[e["path"]] = (e["sha"], e["mode"])
        elif e["type"] == "tree":
            remote_trees[e["path"]] = e["sha"]
            if e["path"] == "crates":
                crates_tree_sha = e["sha"]
    print(f"remote scoped blobs: {len(remote)}", flush=True)
    if crates_tree_sha is None:
        print("FATAL: no crates tree in remote root")
        return 1

    local = {}
    contents = {}
    for scope in SCOPES:
        root = os.path.join(LOCAL, scope)
        for dirpath, _dirs, files in os.walk(root):
            for name in files:
                full = os.path.join(dirpath, name)
                rel = os.path.relpath(full, LOCAL).replace(os.sep, "/")
                with open(full, "rb") as fh:
                    content = fh.read()
                local[rel] = blob_sha(content)
                contents[rel] = content
    print(f"local scoped blobs: {len(local)}", flush=True)

    cache_path = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                              "push_cache.json")
    cache = {}
    if os.path.exists(cache_path):
        with open(cache_path) as fh:
            cache = json.load(fh)

    uploaded = 0
    for path in sorted(local):
        sha = local[path]
        if remote.get(path, (None,))[0] == sha:
            continue
        if cache.get(path) == sha:
            continue
        s, blob = api("POST", f"/repos/{REPO}/git/blobs",
                      {"content": base64.b64encode(
                          contents[path]).decode("ascii"),
                       "encoding": "base64"})
        if s not in (200, 201) or blob.get("sha") != sha:
            print(f"FATAL: blob upload {path} HTTP {s}")
            return 1
        cache[path] = sha
        with open(cache_path, "w") as fh:
            json.dump(cache, fh)
        uploaded += 1
        if uploaded % 25 == 0:
            print(f"  uploaded {uploaded}", flush=True)
    print(f"blobs uploaded this run: {uploaded} "
          f"(cache holds {len(cache)})", flush=True)

    roots = build_local_tree(local)
    new_scope_trees = {}
    for root in SCOPE_ROOTS:
        create_dirs_bottom_up(roots[root], root, remote_trees)
        new_scope_trees[root] = roots[root].sha
        print(f"scope tree {root}: {roots[root].sha}", flush=True)

    # Patch the crates tree with the new scope subtrees (if changed).
    crates_entries = []
    for root in SCOPE_ROOTS:
        name = root.split("/", 1)[1]
        if remote_trees.get(root) != new_scope_trees[root]:
            crates_entries.append({"path": name, "mode": "040000",
                                   "type": "tree",
                                   "sha": new_scope_trees[root]})
    if crates_entries:
        status, new_crates = api(
            "POST", f"/repos/{REPO}/git/trees",
            {"base_tree": crates_tree_sha, "tree": crates_entries},
            retry_5xx=True)
        if status not in (200, 201):
            print(f"FATAL: crates tree create HTTP {status}: {new_crates}")
            return 1
        new_crates_sha = new_crates["sha"]
        print(f"new crates tree: {new_crates_sha}", flush=True)
        status, new_root = api(
            "POST", f"/repos/{REPO}/git/trees",
            {"base_tree": base_tree,
             "tree": [{"path": "crates", "mode": "040000", "type": "tree",
                       "sha": new_crates_sha}]},
            retry_5xx=True)
        if status not in (200, 201):
            print(f"FATAL: root tree create HTTP {status}: {new_root}")
            return 1
        new_root_sha = new_root["sha"]
    else:
        new_root_sha = base_tree
        print("scope trees unchanged; root tree stays", flush=True)
    print(f"new root tree: {new_root_sha}", flush=True)

    if new_root_sha == base_tree:
        print("nothing to push")
        return 0

    author = {"name": "OpenFallout3 wiring lane",
              "email": "wiring@local",
              "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    status, new_commit = api(
        "POST", f"/repos/{REPO}/git/commits",
        {"message": "Wire the game-body spine: real state, seam backends, "
                    "all 112 dispatch slots implemented (models, generated "
                    "code, canon-traced implementations); fo3_generated "
                    "replaced with the selected 2691-module crate",
         "tree": new_root_sha, "parents": [head],
         "author": author, "committer": author})
    if status not in (200, 201):
        print(f"FATAL: commit create HTTP {status}: {new_commit}")
        return 1
    print(f"new commit: {new_commit['sha']}", flush=True)

    status, moved = api("PATCH", f"/repos/{REPO}/git/refs/heads/{BRANCH}",
                        {"sha": new_commit["sha"], "force": False})
    if status != 200:
        print(f"FATAL: ref update HTTP {status}: {moved}")
        return 1
    print(f"ref moved: {BRANCH} -> {new_commit['sha']}", flush=True)

    # Verify: remote tree at the new commit must match the local scope.
    status, vtree = api(
        "GET", f"/repos/{REPO}/git/trees/{new_root_sha}?recursive=1")
    if status != 200 or vtree.get("truncated"):
        print(f"FATAL: verify fetch HTTP {status} "
              f"truncated={vtree.get('truncated')}")
        return 1
    vremote = {}
    for e in vtree["tree"]:
        if e["type"] == "blob" and e["path"].startswith(SCOPES):
            vremote[e["path"]] = e["sha"]
    if vremote != local:
        only_r = sorted(set(vremote) - set(local))[:5]
        only_l = sorted(set(local) - set(vremote))[:5]
        diff = [p for p in set(local) & set(vremote)
                if local[p] != vremote[p]][:5]
        print(f"FATAL: verify mismatch. only-remote={only_r} "
              f"only-local={only_l} sha-diff={diff}")
        return 1
    print(f"verified: remote scoped blobs == local ({len(local)} files)",
          flush=True)
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                           "push_result.json"), "w") as fh:
        json.dump({"commit": new_commit["sha"], "tree": new_root_sha,
                   "branch": BRANCH}, fh)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RateLimited as exc:
        print(f"FATAL: rate limited, aborting without retry: {exc}")
        sys.exit(2)
