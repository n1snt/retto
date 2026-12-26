from pathlib import Path

# Any exception must name the file here and explain why in docs/architecture.md.
exceptions = {}
sources = [Path("build.rs"), Path("Makefile")]
for folder in ["src", "examples", "native", "scripts", "site", ".github/workflows"]:
    sources.extend(p for p in Path(folder).rglob("*")
                   if p.suffix in {".rs", ".py", ".swift", ".m", ".h", ".yml", ".css", ".sh", ".js", ".html", ".mjs"})
failed = []
for path in sorted(sources):
    if path.name.startswith(("test_", "test-")) or path.name == "tests.rs":
        continue
    count = sum(bool(line.strip()) for line in path.read_text().splitlines())
    if count >= 300:
        print(f"review size: {path} ({count} nonblank lines)")
    if count > exceptions.get(str(path), 400):
        failed.append(str(path))
if failed:
    raise SystemExit(f"split oversized files: {failed}")
