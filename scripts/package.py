import json
import plistlib
import shutil
import subprocess
import tempfile
from pathlib import Path
from cask import write_casks
from smoke import smoke
from version import version, validate


def command(*args):
    subprocess.run(args, check=True)


def notices(resources):
    packages = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version=1", "--locked", "--offline"]
    ))["packages"]
    with (resources / "ThirdPartyNotices.txt").open("w") as out:
        for pkg in packages:
            if not pkg["source"]:
                continue
            folder = Path(pkg["manifest_path"]).parent
            print(pkg["name"], pkg["version"], pkg["license"], file=out)
            for license_file in sorted(folder.glob("LICENSE*")):
                print(license_file.read_text(), file=out)


def package(v):
    validate("v" + v, v)
    root = Path("target")
    dist = root / "dist"
    if dist.exists():
        shutil.rmtree(dist)
    dist.mkdir()
    app = root / "Retto.app"
    if app.exists():
        shutil.rmtree(app)
    contents = app / "Contents"
    resources = contents / "Resources"
    resources.mkdir(parents=True)
    shutil.copy("LICENSE", resources)
    notices(resources)
    command("xcrun", "--sdk", "macosx", "swift", "scripts/icon.swift")
    command("iconutil", "-c", "icns", root / "Retto.iconset", "-o", resources / "Retto.icns")
    binary = Path("Contents/MacOS/retto")
    (app / binary).parent.mkdir()
    shutil.copy(root / "release/retto", app / binary)
    info = dict(CFBundleExecutable="retto", CFBundleName="Retto", CFBundleIconFile="Retto",
                CFBundleIdentifier="local.retto.window-manager",
                CFBundleShortVersionString=v.split("-")[0],
                CFBundleVersion=v.split("-")[0], CFBundlePackageType="APPL",
                LSMinimumSystemVersion="14.0", LSUIElement=True)
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    command("codesign", "--force", "--sign", "-", app)
    arch = subprocess.check_output(["lipo", "-archs", app / binary], text=True).strip()
    if arch not in ("arm64", "x86_64"):
        raise ValueError(arch)
    archive = dist / f"Retto-{v}-macOS-{arch}.zip"
    command("ditto", "-c", "-k", "--keepParent", app, archive)
    for recipe in write_casks(archive, v, arch, root / "homebrew/Casks"):
        command("/usr/bin/ruby", "-c", recipe)
    with tempfile.TemporaryDirectory() as tmp:
        command("ditto", "-x", "-k", archive, tmp)
        extracted = Path(tmp) / app.name
        command("codesign", "--verify", "--strict", extracted)
        smoke(extracted / binary, v)
    subprocess.run(["shasum", "-a", "256", "-c", "SHA256SUMS"], cwd=dist, check=True)


if __name__ == "__main__":
    package(version())
