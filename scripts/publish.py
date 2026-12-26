"""Only run in the release workflow after verifying the exact tag."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
from cask import release_recipe


def gh(*args):
    return subprocess.check_output(["gh", *args], text=True)


def api(endpoint):
    return json.loads(gh("api", "repos/{owner}/{repo}/" + endpoint))


def check_ref(tag):
    obj = api(f"git/ref/tags/{tag}")["object"]
    if obj["type"] == "tag":
        obj = api("git/tags/" + obj["sha"])["object"]
    if obj["type"] != "commit":
        raise RuntimeError("Expected a tag pointing to a commit")
    remote = obj["sha"]
    local = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    if remote != local:
        raise RuntimeError("Tag moved; refusing publication")


def notes(tag):
    section = "## " + tag[1:] + "\n"
    changelog = Path("CHANGELOG.md").read_text()
    if section not in changelog:
        raise ValueError("Missing changelog heading: " + section)
    body = changelog.split(section, 1)[1].split("\n## ", 1)[0].strip()
    if not body:
        raise ValueError("Empty changelog entry")
    return body + """

macOS 14+, Apple Silicon. Verify with `shasum -a 256 -c SHA256SUMS`.
The optional retto.rb cask links the CLI when installed via a tap.
The app is ad-hoc signed, not notarized. See README for installation,
Accessibility permissions and source builds. Source available under MITNC-1.1."""


def verify_package(dist, tag):
    archive = f"Retto-{tag[1:]}-macOS-arm64.zip"
    names = {archive, "retto.rb", "SHA256SUMS"}
    if {p.name for p in dist.iterdir()} != names:
        raise ValueError("Unexpected artifact set")
    sha = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in dist.iterdir()}
    if (dist / "retto.rb").read_text() != release_recipe(tag[1:], "arm64", sha[archive]):
        raise ValueError("Cask does not match release archive")
    sums = "".join(f"{sha[name]}  {name}\n" for name in (archive, "retto.rb"))
    if (dist / "SHA256SUMS").read_text() != sums:
        raise ValueError("Checksum mismatch")
    return sha


def publish(tag):
    dist = Path("target/dist")
    sha = verify_package(dist, tag)
    names = set(sha)
    check_ref(tag)
    prerelease = "-" in tag
    body = notes(tag)
    pages = json.loads(gh("api", "--paginate", "--slurp", "repos/{owner}/{repo}/releases"))
    matches = [r for page in pages for r in page if r["tag_name"] == tag]
    if len(matches) > 1 or any(not r["draft"] for r in matches):
        raise RuntimeError("Release already published or ambiguous; never replace it")
    if not matches:
        flags = ["--prerelease"] if prerelease else []
        gh("release", "create", tag, "--verify-tag", "--draft",
           "--title", "Retto " + tag, "--notes", body, *flags)
    release = json.loads(gh("release", "view", tag, "--json", "databaseId,isDraft"))
    if not release["isDraft"]:
        raise RuntimeError("Not a draft")
    endpoint = "releases/" + str(release["databaseId"])
    existing = verify_assets(api(endpoint), sha)
    for name in sorted(names - existing):
        gh("release", "upload", tag, str(dist / name))
    if verify_assets(api(endpoint), sha) != names:
        raise RuntimeError("Missing upload")
    check_ref(tag)
    gh("api", "--method", "PATCH", "repos/{owner}/{repo}/" + endpoint,
       "-F", "draft=false", "-F", f"prerelease={str(prerelease).lower()}",
       "-f", "make_latest=" + ("false" if prerelease else "true"), "-f", "body=" + body)


def verify_assets(release, sha):
    if not release["draft"]:
        raise RuntimeError("Refusing to change published release")
    for asset in release["assets"]:
        name = asset["name"]
        if (name not in sha or asset["state"] != "uploaded"
                or asset.get("digest") != "sha256:" + sha[name]):
            raise RuntimeError(f"Unexpected draft asset: {name}. Inspect before retry")
    return {asset["name"] for asset in release["assets"]}


if __name__ == "__main__":
    publish(os.environ["GITHUB_REF_NAME"])
