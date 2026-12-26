"""Build a Homebrew recipe for the exact ZIP, never a floating latest release."""
import hashlib
import os
import re


def recipe(version, arch, digest, url):
    if arch:
        checks = f'sha256 "{digest}"'
        requirement = f"depends_on arch: :{arch}\n  "
    else:
        checks = ('arch arm: "arm64", intel: "x86_64"\n  '
                  f'sha256 arm: "{digest["arm64"]}", intel: "{digest["x86_64"]}"')
        requirement = ""
    return f'''cask "retto" do
  version "{version}"
  {checks}

  url "{url}"
  name "Retto"
  desc "Keyboard-driven window tiling with configurable gaps and animations"
  homepage "https://github.com/n1snt/retto"

  {requirement}depends_on macos: :sonoma

  app "Retto.app"
  binary "#{{appdir}}/Retto.app/Contents/MacOS/retto"
end
'''


def release_recipe(version, arch, digest):
    repo = os.environ.get("GITHUB_REPOSITORY", "n1snt/retto")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repo):
        raise ValueError("Invalid GitHub repository")
    suffix = arch or "#{arch}"
    url = f"https://github.com/{repo}/releases/download/v#{{version}}/Retto-#{{version}}-macOS-{suffix}.zip"
    return recipe(version, arch, digest, url)


def write_casks(archive, version, arch, local_dir):
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    release = archive.with_name("retto.rb")
    release.write_text(release_recipe(version, arch, digest))
    local = local_dir / "retto.rb"
    local.parent.mkdir(parents=True, exist_ok=True)
    local.write_text(recipe(version, arch, digest, archive.resolve().as_uri()))
    checksum = hashlib.sha256(release.read_bytes()).hexdigest()
    archive.with_name("SHA256SUMS").write_text(
        f"{digest}  {archive.name}\n{checksum}  retto.rb\n"
    )
    return local, release
