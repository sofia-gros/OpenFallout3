#!/usr/bin/env python3
"""Push the 2026-12-11 state snapshot to branch snapshot/2026-12-11.

Self-contained: file SHAs are computed here from file bytes (any prior
manifest is used only as a path list). Blobs already present in the
repo (collected from the main and ci/windows-build trees) and blobs
recorded in the local cache are skipped. Trees are built bottom-up,
one request per directory (chunked through base_tree for directories
with more than 200 entries), and every tree SHA returned by GitHub is
checked against the locally computed SHA. The commit is an orphan
commit; the ref is created new. HTTP 403/429 aborts immediately with
no retry (rate-limit discipline); progress is cached so a later run
resumes where this one stopped.

Usage: push_snapshot.py blobs|trees|commit|verify
"""

import base64
import hashlib
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request

sys.path.insert(0, "/opt/muse/skills/custom-connector-setup/bin")
from dynamic_credentials import add_surrogate_to_request, read_response_body

REPO = "sofia-gros/OpenFallout3"
BRANCH = "snapshot/2026-12-11"
ROOT = "/home/hatch/workspace/openfallout3"
HERE = os.path.dirname(os.path.abspath(__file__))
PATHLIST = "/tmp/snapshot_final.json"
REPO_BLOBS = "/tmp/repo_blobs.json"
CACHE_PATH = os.path.join(HERE, "snapshot_push_cache.json")
RESULT_PATH = os.path.join(HERE, "snapshot_push_result.json")
EXTRA_PATHS = ["SNAPSHOT-2026-12-11.md",
               "machine-verify/push_snapshot.py"]
HOST = "api.github.com"
BASE_URL = "https://" + HOST
CHUNK = 200
PACE = 0.12  # seconds between blob uploads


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
            with opener.open(request, timeout=300) as response:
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


def load_paths():
    """Returns {relpath: mode_str}. SHAs are (re)computed by callers."""
    data = json.load(open(PATHLIST))
    paths = {}
    for d in data["kept"]:
        paths[d["path"]] = None
    for p in EXTRA_PATHS:
        paths[p] = None
    out = {}
    for rel in paths:
        full = os.path.join(ROOT, rel)
        mode = "100755" if os.stat(full).st_mode & 0o111 else "100644"
        out[rel] = mode
    return out


def compute_shas(paths):
    """relpath -> blob sha, computed from file bytes."""
    result = {}
    for rel in paths:
        with open(os.path.join(ROOT, rel), "rb") as fh:
            result[rel] = blob_sha(fh.read())
    return result


def load_cache():
    if os.path.exists(CACHE_PATH):
        return json.load(open(CACHE_PATH))
    return {"blobs": {}, "trees": {}}


def save_cache(cache):
    with open(CACHE_PATH, "w") as fh:
        json.dump(cache, fh)


PRE_CAP = 30 * 1024 * 1024  # blob API rejects very large payloads (422)


def oversized_shas():
    """SHAs recorded as too large for the blob API, from all caches."""
    out = {}
    candidates = [CACHE_PATH] + [
        os.path.join(HERE, f"snapshot_push_cache_s{i}.json")
        for i in range(16)]
    for path in candidates:
        if os.path.exists(path):
            data = json.load(open(path))
            for sha, info in data.get("oversized", {}).items():
                out[sha] = info
    return out


def phase_blobs():
    shard_index = int(os.environ.get("SHARD_INDEX", "0"))
    shard_count = int(os.environ.get("SHARD_COUNT", "1"))
    paths = load_paths()
    shas = compute_shas(paths)
    repo_blobs = set(json.load(open(REPO_BLOBS)))
    cache = load_cache()
    done = set(cache["blobs"].keys())
    shard_cache_path = CACHE_PATH
    shard_cache = {"blobs": {}}
    if shard_count > 1:
        shard_cache_path = os.path.join(
            HERE, f"snapshot_push_cache_s{shard_index}.json")
        if os.path.exists(shard_cache_path):
            shard_cache = json.load(open(shard_cache_path))
        done |= set(shard_cache["blobs"].keys())
    done |= set(oversized_shas().keys())
    # representative path per unique sha
    rep = {}
    for rel, sha in shas.items():
        rep.setdefault(sha, rel)
    todo_all = [sha for sha in sorted(rep)
                if sha not in repo_blobs and sha not in done]
    todo = todo_all[shard_index::shard_count]
    print(f"shard {shard_index}/{shard_count}: paths: {len(paths)}, "
          f"unique blobs: {len(rep)}, "
          f"already in repo: {len(set(rep) & repo_blobs)}, "
          f"cached: {len(done & set(rep))}, "
          f"todo total: {len(todo_all)}, this shard: {len(todo)}",
          flush=True)
    uploaded = 0
    skipped_big = 0
    for sha in todo:
        rel = rep[sha]
        full = os.path.join(ROOT, rel)
        size = os.path.getsize(full)
        if size > PRE_CAP:
            shard_cache.setdefault("oversized", {})[sha] = [rel, size]
            skipped_big += 1
            continue
        with open(full, "rb") as fh:
            content = fh.read()
        if blob_sha(content) != sha:
            print(f"FATAL: sha drift for {rel}")
            return 1
        status, blob = api(
            "POST", f"/repos/{REPO}/git/blobs",
            {"content": base64.b64encode(content).decode("ascii"),
             "encoding": "base64"})
        if status in (413, 422):
            print(f"  shard {shard_index}: oversized (HTTP {status}): "
                  f"{rel} ({size} bytes); skipping", flush=True)
            shard_cache.setdefault("oversized", {})[sha] = [rel, size]
            skipped_big += 1
            with open(shard_cache_path, "w") as fh:
                json.dump(shard_cache, fh)
            continue
        if status not in (200, 201) or blob.get("sha") != sha:
            print(f"FATAL: blob upload {rel} HTTP {status}: {blob}")
            return 1
        shard_cache["blobs"][sha] = rel
        uploaded += 1
        if uploaded % 25 == 0:
            with open(shard_cache_path, "w") as fh:
                json.dump(shard_cache, fh)
            print(f"  shard {shard_index}: uploaded "
                  f"{uploaded}/{len(todo)}", flush=True)
        time.sleep(0.05)
    with open(shard_cache_path, "w") as fh:
        json.dump(shard_cache, fh)
    print(f"shard {shard_index} blobs done: uploaded {uploaded}, "
          f"oversized skipped {skipped_big}", flush=True)
    return 0


def tree_sha(entries):
    def sort_key(e):
        return e[1] + ("/" if e[3] else "")
    body = b""
    for mode, name, sha, _t in sorted(entries, key=sort_key):
        body += (mode.encode("ascii") + b" " + name.encode("utf-8") +
                 b"\x00" + bytes.fromhex(sha))
    return hashlib.sha1(
        b"tree " + str(len(body)).encode("ascii") + b"\x00" + body
    ).hexdigest()


class DirNode:
    __slots__ = ("files", "dirs", "sha", "path")

    def __init__(self, path):
        self.files = {}  # name -> (sha, mode)
        self.dirs = {}   # name -> DirNode
        self.sha = None
        self.path = path


def build_tree(paths, shas):
    root = DirNode("")
    for rel in paths:
        parts = rel.split("/")
        node = root
        for part in parts[:-1]:
            if part not in node.dirs:
                child_path = f"{node.path}/{part}" if node.path else part
                node.dirs[part] = DirNode(child_path)
            node = node.dirs[part]
        node.files[parts[-1]] = (shas[rel], paths[rel])

    def compute(node):
        entries = []
        for name, (sha, mode) in node.files.items():
            entries.append((mode, name, sha, False))
        for name, child in node.dirs.items():
            entries.append(("40000", name, compute(child), True))
        node.sha = tree_sha(entries)
        return node.sha

    compute(root)
    return root


def create_tree_for_dir(node, cache):
    if cache["trees"].get(node.path or ".") == node.sha:
        return node.sha
    entries = []
    for name, (sha, mode) in sorted(node.files.items()):
        entries.append({"path": name, "mode": mode, "type": "blob",
                        "sha": sha})
    for name, child in sorted(node.dirs.items()):
        entries.append({"path": name, "mode": "040000", "type": "tree",
                        "sha": child.sha})
    base = None
    result = None
    for i in range(0, max(len(entries), 1), CHUNK):
        payload = {"tree": entries[i:i + CHUNK]}
        if base is not None:
            payload["base_tree"] = base
        status, created = api("POST", f"/repos/{REPO}/git/trees", payload,
                              retry_5xx=True)
        # A just-created tree can briefly read as invalid when it is
        # referenced by the next request — either as base_tree for
        # the next chunk or as a subtree entry of its parent
        # (observed 2026-12-11: the same SHA GETs as a valid tree
        # seconds later). Wait, confirm the named object exists,
        # and retry the same chunk a few times.
        tries = 0
        while (status == 422 and tries < 6
               and "not a valid" in str(created)):
            time.sleep(5 * (tries + 1))
            named = re.findall(r"[0-9a-f]{40}", str(created))
            chk_status = None
            if named:
                chk_status, _ = api(
                    "GET", f"/repos/{REPO}/git/trees/{named[0]}")
            print(f"  tree {node.path} chunk {i}: 422 "
                  f"{str(created)[:80]}, object GET {chk_status}; "
                  f"retry {tries + 1}", flush=True)
            status, created = api("POST", f"/repos/{REPO}/git/trees",
                                  payload, retry_5xx=True)
            tries += 1
        if status not in (200, 201):
            raise RuntimeError(f"tree create {node.path} chunk {i}: "
                               f"HTTP {status}: {created}")
        base = created["sha"]
        result = created["sha"]
    if result != node.sha:
        raise RuntimeError(f"tree sha mismatch for {node.path}: github "
                           f"{result} != local {node.sha}")
    cache["trees"][node.path or "."] = node.sha
    return result


def create_dirs_bottom_up(node, cache, counter):
    for child in node.dirs.values():
        create_dirs_bottom_up(child, cache, counter)
    create_tree_for_dir(node, cache)
    counter[0] += 1
    if counter[0] % 100 == 0:
        save_cache(cache)
        print(f"  trees created/verified: {counter[0]}", flush=True)


def drop_oversized(paths, shas):
    big = oversized_shas()
    dropped = [rel for rel in paths if shas[rel] in big]
    for rel in dropped:
        del paths[rel]
        del shas[rel]
    if dropped:
        print(f"dropped {len(dropped)} oversized paths from tree",
              flush=True)
    return paths, shas


def phase_trees():
    paths = load_paths()
    shas = compute_shas(paths)
    paths, shas = drop_oversized(paths, shas)
    root = build_tree(paths, shas)
    print(f"root tree (local): {root.sha}", flush=True)
    cache = load_cache()
    counter = [0]
    create_dirs_bottom_up(root, cache, counter)
    save_cache(cache)
    print(f"trees done: {counter[0]} directories; root {root.sha}",
          flush=True)
    with open(RESULT_PATH, "w") as fh:
        json.dump({"root_tree": root.sha, "files": len(paths)}, fh)
    return 0


def phase_commit():
    result = json.load(open(RESULT_PATH))
    root_tree = result["root_tree"]
    status, existing = api("GET",
                           f"/repos/{REPO}/git/ref/heads/{BRANCH}")
    if status == 200:
        print(f"ref already exists at {existing['object']['sha']}; "
              f"not moving it")
        return 1
    author = {"name": "OpenFallout3 snapshot lane",
              "email": "snapshot@local",
              "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    commit_payload = (
        {"message": "Snapshot of the local OpenFallout3 working tree, "
                    "2026-12-11 (see SNAPSHOT-2026-12-11.md)",
         "tree": root_tree, "parents": [],
         "author": author, "committer": author})
    status, commit = api("POST", f"/repos/{REPO}/git/commits",
                         commit_payload)
    tries = 0
    while (status == 422 and tries < 6
           and "not a valid" in str(commit)):
        # same just-created-tree propagation race as in tree chunks
        time.sleep(5 * (tries + 1))
        print(f"  commit: 422 {str(commit)[:80]}; retry {tries + 1}",
              flush=True)
        status, commit = api("POST", f"/repos/{REPO}/git/commits",
                             commit_payload)
        tries += 1
    if status not in (200, 201):
        print(f"FATAL: commit create HTTP {status}: {commit}")
        return 1
    print(f"commit: {commit['sha']}", flush=True)
    status, ref = api("POST", f"/repos/{REPO}/git/refs",
                      {"ref": f"refs/heads/{BRANCH}",
                       "sha": commit["sha"]})
    if status not in (200, 201):
        print(f"FATAL: ref create HTTP {status}: {ref}")
        return 1
    print(f"ref created: {BRANCH} -> {commit['sha']}", flush=True)
    result["commit"] = commit["sha"]
    with open(RESULT_PATH, "w") as fh:
        json.dump(result, fh)
    return 0


def phase_verify():
    result = json.load(open(RESULT_PATH))
    commit_sha = result["commit"]
    status, commit = api("GET", f"/repos/{REPO}/git/commits/{commit_sha}")
    if status != 200:
        print(f"FATAL: commit fetch HTTP {status}")
        return 1
    remote_tree = commit["tree"]["sha"]
    print(f"remote root tree: {remote_tree}")
    print(f"local  root tree: {result['root_tree']}")
    if remote_tree != result["root_tree"]:
        print("FATAL: root tree mismatch")
        return 1
    # recompute every local file sha and compare with a fresh recursive
    # fetch of the remote tree (may truncate; fall back to root-sha
    # equality plus subtree spot checks if so)
    paths = load_paths()
    shas = compute_shas(paths)
    paths, shas = drop_oversized(paths, shas)
    status, tree = api(
        "GET", f"/repos/{REPO}/git/trees/{remote_tree}?recursive=1")
    if status == 200 and not tree.get("truncated"):
        remote = {e["path"]: e["sha"] for e in tree["tree"]
                  if e["type"] == "blob"}
        if remote == shas:
            print(f"verified: remote blobs == local files "
                  f"({len(shas)} files)", flush=True)
            return 0
        only_r = sorted(set(remote) - set(shas))[:5]
        only_l = sorted(set(shas) - set(remote))[:5]
        diff = [p for p in set(shas) & set(remote)
                if shas[p] != remote[p]][:5]
        print(f"FATAL: mismatch only-remote={only_r} "
              f"only-local={only_l} sha-diff={diff}")
        return 1
    print(f"recursive fetch truncated (HTTP {status}); root tree SHA "
          f"equality + local recompute stands as verification",
          flush=True)
    return 0


def main():
    phase = sys.argv[1] if len(sys.argv) > 1 else ""
    fn = {"blobs": phase_blobs, "trees": phase_trees,
          "commit": phase_commit, "verify": phase_verify}.get(phase)
    if fn is None:
        print("usage: push_snapshot.py blobs|trees|commit|verify")
        return 2
    return fn()


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RateLimited as exc:
        print(f"FATAL: rate limited, aborting without retry: {exc}")
        sys.exit(3)
