import unittest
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

    def test_release_notes(self):
        self.assertIn("SHA256SUMS", notes("v" + version()))
