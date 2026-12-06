"""Publish the Windows installer and signed updater manifest to GitHub Releases.

Requires Python 3 and requests. Git Credential Manager supplies authentication;
credentials are kept in memory and never written to the repository.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

import requests

REPO = "Alln13k/Cykit"
API = f"https://api.github.com/repos/{REPO}"
ROOT = Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path, help="NSIS bundle directory")
    parser.add_argument("--publish", action="store_true", help="Publish after uploading and checking all assets")
    args = parser.parse_args()
    bundle = args.bundle.resolve()
    version = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))["version"]
    tag = f"v{version}"
    installers = list(bundle.glob(f"Cykit_{version}_x64-setup.exe"))
    if len(installers) != 1:
        raise RuntimeError("Exactly one matching Windows x64 installer is required")
    installer = installers[0]
    signature = installer.with_suffix(".exe.sig")
    if not signature.is_file():
        raise RuntimeError("Missing updater signature")
    if subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT, text=True).strip():
        raise RuntimeError("Commit all source changes before publishing")
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    remote = subprocess.check_output(["git", "ls-remote", "origin", "refs/heads/main"], cwd=ROOT, text=True).split()[0]
    if commit != remote:
        raise RuntimeError("Push the release commit to main before publishing")

    credential = subprocess.run(
        ["git", "credential", "fill"], input="protocol=https\nhost=github.com\n\n",
        text=True, capture_output=True, check=True,
        env={**os.environ, "GIT_TERMINAL_PROMPT": "0"},
    )
    values = dict(line.split("=", 1) for line in credential.stdout.splitlines() if "=" in line)
    token = values.get("password")
    if not token:
        raise RuntimeError("No GitHub credential available in Git Credential Manager")
    session = requests.Session()
    session.headers.update({"Authorization": f"Bearer {token}", "Accept": "application/vnd.github+json", "User-Agent": "Cykit Release Publisher"})

    def call(method, url, **kwargs):
        response = session.request(method, url, timeout=180, **kwargs)
        if not response.ok:
            raise RuntimeError(f"GitHub returned HTTP {response.status_code}; release remains a draft")
        return response.json()

    releases = call("GET", f"{API}/releases?per_page=100")
    if any(item["tag_name"] == tag for item in releases):
        raise RuntimeError(f"{tag} already exists; inspect it before retrying")
    notes = (ROOT / "docs/release-notes.md").read_text(encoding="utf-8")
    release = call("POST", f"{API}/releases", json={"tag_name": tag, "target_commitish": commit, "name": f"Cykit {version}", "body": notes, "draft": True, "prerelease": False})
    upload_url = release["upload_url"].split("{", 1)[0]

    def upload(path, content_type):
        with path.open("rb") as stream:
            asset = call("POST", upload_url, params={"name": path.name}, headers={"Content-Type": content_type}, data=stream)
        if asset["size"] != path.stat().st_size or asset["state"] != "uploaded":
            raise RuntimeError("GitHub asset upload did not complete")
        return asset

    exe_asset = upload(installer, "application/octet-stream")
    upload(signature, "text/plain")
    manifest = {
        "version": version,
        "notes": "Thèmes Worket clair/sombre/système, thème personnalisé, sauvegardes locales et réglages de mise à jour.",
        "platforms": {"windows-x86_64": {"url": f"https://github.com/{REPO}/releases/download/{tag}/{installer.name}", "signature": signature.read_text().strip()}},
    }
    manifest_path = bundle / "latest.json"
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    upload(manifest_path, "application/json")
    checksums = bundle / "SHA256SUMS.txt"
    checksums.write_text("".join(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in [installer, signature, manifest_path]), encoding="utf-8")
    upload(checksums, "text/plain")
    assets = call("GET", f"{API}/releases/{release['id']}/assets")
    if len(assets) != 4:
        raise RuntimeError("Expected four release assets")
    if args.publish:
        release = call("PATCH", f"{API}/releases/{release['id']}", json={"draft": False, "make_latest": "true"})
    print(json.dumps({"url": release["html_url"], "draft": release["draft"], "assets": [{"name": a["name"], "size": a["size"]} for a in assets]}, indent=2))


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        print(f"Publication failed: {error}", file=sys.stderr)
        sys.exit(1)
