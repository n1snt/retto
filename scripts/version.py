import json
import re
import subprocess
import sys

NUMBER = r"(?:0|[1-9][0-9]*)"
PART = rf"(?:{NUMBER}|[0-9]*[A-Za-z-][0-9A-Za-z-]*)"
TAG = re.compile(rf"v{NUMBER}\.{NUMBER}\.{NUMBER}(?:-{PART}(?:\.{PART})*)?")


def version():
    data = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"]
    )
    return json.loads(data)["packages"][0]["version"]


def validate(tag, current):
    if not TAG.fullmatch(tag):
        raise ValueError("expected vMAJOR.MINOR.PATCH with optional SemVer prerelease")
    if tag != "v" + current:
        raise ValueError(f"expected v{current}, got {tag}")


if __name__ == "__main__":
    current = version()
    validate(sys.argv[1] if len(sys.argv) > 1 else "v" + current, current)
    print(current)
