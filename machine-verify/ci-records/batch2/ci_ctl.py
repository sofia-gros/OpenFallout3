#!/usr/bin/env python3
"""CI control for build-canon-records batch 2 via the custom.github
connector (surrogate auth; no credential value handled).

Usage:
  ci_ctl.py dispatch <batch>          -> prints the new run id
  ci_ctl.py wait <run_id>             -> polls to completion, prints
                                         status/conclusion
  ci_ctl.py retrieve <run_id> <attempt> <dest_dir>
                                      -> downloads records-out/<id>-<attempt>/
"""
import base64
import json
import os
import sys
import time

sys.path.insert(0, os.path.expanduser(
    "~/workspace/custom-connectors/custom.github/bin"))
import subprocess  # noqa: E402

GH = os.path.expanduser(
    "~/workspace/custom-connectors/custom.github/bin/gh_api.py")
REPO = "/repos/sofia-gros/OpenFallout3"
BRANCH = "ci/windows-build"


def api(method, path, body=None):
    cmd = ["python3", GH, "request", method, REPO + path]
    bf = None
    if body is not None:
        bf = "/tmp/ci_ctl_body.json"
        with open(bf, "w") as f:
            json.dump(body, f)
        cmd += ["--body", bf]
    out = subprocess.run(cmd, capture_output=True, text=True)
    if out.returncode != 0:
        raise RuntimeError("gh_api failed: %s %s" % (out.stderr, out.stdout))
    return json.loads(out.stdout) if out.stdout.strip() else {}


def dispatch(batch):
    before = api("GET", "/actions/workflows/build-canon-records.yml/"
                        "runs?branch=%s&per_page=5" % BRANCH)
    known = {r["id"] for r in before.get("workflow_runs", [])}
    api("POST", "/actions/workflows/build-canon-records.yml/dispatches",
        {"ref": BRANCH, "inputs": {"batch": batch}})
    for _ in range(30):
        time.sleep(4)
        runs = api("GET", "/actions/workflows/build-canon-records.yml/"
                          "runs?branch=%s&per_page=5" % BRANCH)
        for r in runs.get("workflow_runs", []):
            if r["id"] not in known and r["event"] == "workflow_dispatch":
                print(r["id"])
                return r["id"]
    raise RuntimeError("dispatch did not produce a run")


def wait(run_id):
    while True:
        r = api("GET", "/actions/runs/%s" % run_id)
        if r["status"] == "completed":
            print("%s %s" % (r["status"], r["conclusion"]))
            return r["conclusion"]
        time.sleep(20)


def retrieve(run_id, attempt, dest):
    ref = api("GET", "/git/ref/heads/%s" % BRANCH)
    head = ref["object"]["sha"]
    commit = api("GET", "/git/commits/%s" % head)
    tree = api("GET", "/git/trees/%s?recursive=1" % commit["tree"]["sha"])
    prefix = "records-out/%s-%s/" % (run_id, attempt)
    os.makedirs(dest, exist_ok=True)
    n = 0
    for e in tree["tree"]:
        if e["type"] == "blob" and e["path"].startswith(prefix):
            blob = api("GET", "/git/blobs/%s" % e["sha"])
            rel = e["path"][len(prefix):]
            path = os.path.join(dest, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as f:
                f.write(base64.b64decode(blob["content"]))
            n += 1
            print("got", rel, e.get("size"))
    print("retrieved %d files to %s" % (n, dest))


def artifact(run_id, dest):
    import urllib.request
    import urllib.error
    import zipfile
    import io
    sys.path.insert(0, "/opt/muse/skills/custom-connector-setup/bin")
    from dynamic_credentials import add_surrogate_to_request

    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, *args):
            return None

    arts = api("GET", "/actions/runs/%s/artifacts" % run_id)
    os.makedirs(dest, exist_ok=True)
    for a in arts.get("artifacts", []):
        req = urllib.request.Request(a["archive_download_url"],
                                     method="GET")
        req.add_header("Accept", "application/vnd.github+json")
        add_surrogate_to_request(req, "custom.github",
                                 allowed_hosts=["api.github.com"])
        opener = urllib.request.build_opener(NoRedirect())
        try:
            with opener.open(req, timeout=120) as r:
                data = r.read()
        except urllib.error.HTTPError as e:
            loc = e.headers.get("Location")
            if not loc:
                raise
            with urllib.request.urlopen(loc, timeout=300) as r2:
                data = r2.read()
        zf = zipfile.ZipFile(io.BytesIO(data))
        zf.extractall(dest)
        print("artifact %s -> %s (%d files)"
              % (a["name"], dest, len(zf.namelist())))


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "dispatch":
        dispatch(sys.argv[2])
    elif cmd == "wait":
        wait(sys.argv[2])
    elif cmd == "retrieve":
        retrieve(sys.argv[2], sys.argv[3], sys.argv[4])
    elif cmd == "artifact":
        artifact(sys.argv[2], sys.argv[3])
