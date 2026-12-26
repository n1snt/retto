import unittest
from version import validate


class Tags(unittest.TestCase):
    def test_supported(self):
        for v in ["0.1.0", "1.2.30-rc.1", "0.0.1-0", "2.0.0-alpha-1.09beta"]:
            validate("v" + v, v)

    def test_bad_syntax(self):
        for v in ["01.0.0", "1.0", "1.2.3-", "1.2.3-rc.01", "1.2.3+build",
                  "1.2.3-a..b", "1.2.3\n", "1.2.3-rc_2", "1.2.3/abc"]:
            with self.assertRaisesRegex(ValueError, "SemVer"):
                validate("v" + v, v)

    def test_wrong_version(self):
        with self.assertRaisesRegex(ValueError, "expected v1.0.0"):
            validate("v1.0.1", "1.0.0")
