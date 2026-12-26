"""Validate each native build before combining the two release archives."""
import hashlib
import os
from pathlib import Path
import shutil

from cask import release_recipe
from version import validate, version

ARCHES = ("arm64", "x86_64")


def archive(tag, arch):
    return f"Retto-{tag[1:]}-macOS-{arch}.zip"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def checksums(files):
    return "".join(f"{sha}  {name}\n" for name, sha in files.items())


def verify_package(dist, tag, arch=None):
    arches = (arch,) if arch else ARCHES
    names = [archive(tag, a) for a in arches]
    if {p.name for p in dist.iterdir()} != {*names, "retto.rb", "SHA256SUMS"}:
        raise ValueError("Unexpected artifact set")
    sha = {name: digest(dist / name) for name in names}
    hashes = {a: sha[archive(tag, a)] for a in arches}
    expected = release_recipe(tag[1:], arch, hashes[arch] if arch else hashes)
    if (dist / "retto.rb").read_text() != expected:
        raise ValueError("Cask does not match release archive")
    sha["retto.rb"] = digest(dist / "retto.rb")
    if (dist / "SHA256SUMS").read_text() != checksums(sha):
        raise ValueError("Checksum mismatch")
    sha["SHA256SUMS"] = digest(dist / "SHA256SUMS")
    return sha


def assemble(packages, dist, tag, run):
    files = {}
    hashes = {}
    for arch in ARCHES:
        source = packages / f"release-{run}-{arch}"
        name = archive(tag, arch)
        hashes[arch] = verify_package(source, tag, arch)[name]
        files[name] = source / name
    dist.mkdir()
    for name, source in files.items():
        shutil.copyfile(source, dist / name)
    (dist / "retto.rb").write_text(release_recipe(tag[1:], None, hashes))
    sha = {name: digest(dist / name) for name in [*files, "retto.rb"]}
    (dist / "SHA256SUMS").write_text(checksums(sha))
    verify_package(dist, tag)


if __name__ == "__main__":
    tag = os.environ["GITHUB_REF_NAME"]
    validate(tag, version())
    assemble(Path("target/packages"), Path("target/dist"), tag, os.environ["GITHUB_RUN_ID"])
