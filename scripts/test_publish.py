import hashlib
from pathlib import Path
import tempfile
import unittest

from cask import write_casks
from assemble import ARCHES, archive, assemble, verify_package
from publish import notes, verify_assets
from version import version


class Draft(unittest.TestCase):
    def test_retry_missing_only(self):
        asset = dict(name="a", state="uploaded", digest="sha256:123")
        expected = {"a": "123", "b": "456"}
        draft = dict(draft=True, assets=[asset])
        self.assertEqual(verify_assets(draft, expected), {"a"})
        for changed in [dict(state="starter"), dict(name="extra"), dict(digest="wrong")]:
            with self.assertRaises(RuntimeError):
                verify_assets(dict(draft=True, assets=[dict(asset, **changed)]), expected)
        with self.assertRaises(RuntimeError):
            verify_assets(dict(draft=False, assets=[]), expected)

    def test_casks_target_verified_app_and_publish_only_remote_recipe(self):
        with tempfile.TemporaryDirectory() as tmp:
            dist = Path(tmp) / "dist"
            dist.mkdir()
            archive = dist / "Retto-1.2.3-macOS-arm64.zip"
            archive.write_bytes(b"test archive")
            local, release = write_casks(archive, "1.2.3", "arm64", Path(tmp) / "tap/Casks")
            for recipe in (local, release):
                text = recipe.read_text()
                self.assertIn('binary "#{appdir}/Retto.app/Contents/MacOS/retto"', text)
                self.assertIn("depends_on macos: :sonoma", text)
                self.assertIn(hashlib.sha256(archive.read_bytes()).hexdigest(), text)
            self.assertIn(archive.resolve().as_uri(), local.read_text())
            self.assertIn("/releases/download/v#{version}/", release.read_text())
            self.assertNotIn("file://", release.read_text())
            self.assertIn("retto.rb", verify_package(dist, "v1.2.3", "arm64"))
            release.write_bytes(local.read_bytes())
            with self.assertRaisesRegex(ValueError, "Cask"):
                verify_package(dist, "v1.2.3", "arm64")

    def test_combined_release_requires_both_verified_builds(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            tag = "v1.2.3-rc.1"
            dist = root / "dist"
            for arch in ARCHES:
                source = root / f"release-42-{arch}"
                source.mkdir()
                path = source / archive(tag, arch)
                path.write_bytes(arch.encode())
                write_casks(path, tag[1:], arch, source.parent / "local")
            sums = source / "SHA256SUMS"
            original = sums.read_bytes()
            sums.write_text("wrong")
            with self.assertRaisesRegex(ValueError, "Checksum"):
                assemble(root, dist, tag, "42")
            self.assertFalse(dist.exists())
            sums.write_bytes(original)
            assemble(root, dist, tag, "42")
            self.assertEqual(len(verify_package(dist, tag)), 4)
            cask = (dist / "retto.rb").read_text()
            self.assertIn('arch arm: "arm64", intel: "x86_64"', cask)
            self.assertIn('macOS-#{arch}.zip', cask)
            for arch in ARCHES:
                self.assertIn(hashlib.sha256(arch.encode()).hexdigest(), cask)
            (dist / archive(tag, "arm64")).unlink()
            with self.assertRaisesRegex(ValueError, "artifact set"):
                verify_package(dist, tag)

    def test_release_notes(self):
        self.assertIn("SHA256SUMS", notes("v" + version()))
