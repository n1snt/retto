# Releases and GitHub Pages

## One-time repository settings

No remote URL is assumed. Create or select the owner-approved GitHub repository, set its default branch to main and push reviewed code only with authorization. In **Settings → Actions → General**, allow GitHub-owned actions, enable Actions and allow the workflow's explicit job permissions; keep default workflow permissions read-only. Do not enable write tokens for fork PRs. In **Settings → Pages → Build and deployment → Source**, choose **GitHub Actions**. Allow the default branch in **Settings → Environments → github-pages → Deployment branches and tags**. Protect the default branch and restrict creation of v* tags to trusted maintainers. A tag can select workflow code, so tag protections matter.

Private repositories build and test documentation without publishing it. To opt in only if your GitHub plan supports Pages and the intended site visibility is acceptable, set **Settings → Secrets and variables → Actions → Variables → RETTO_PAGES** to `true`. A private repository does not necessarily mean a private site.

App CI and Pages run independently on PRs and default-branch pushes. App and packaging changes run `make verify-app` on `macos-26-intel`. Pages inputs run the shared Rust tests and `make docs` on Ubuntu. Changes to shared rules and build inputs trigger both. A website-only change doesn't require a Mac; a native-only change doesn't redeploy the site. Only a successful Pages build on a default-branch push can upload and deploy the site. Deployment skips with a notice until the Pages source is GitHub Actions. The deployment environment reports the actual URL. This is a native application: Pages hosts docs, not the macOS runtime. Links work at repository subpaths. No PAT, registry credentials, CNAME or external hosting is required.

## Prepare a version

Cargo.toml package.version is authoritative. Patch for compatible fixes, minor for compatible functionality, major for incompatible changes. During 0.x explicitly call out incompatible changes and bump minor. For example, use 0.1.1 for a fix after 0.1.0, 0.2.0-rc.1 for a preview of new features, then 0.2.0 for stable. No build metadata in release tags.

1. Change only the package version, run `cargo check --offline` after locked installation to refresh the root lock entry, and inspect Cargo.lock. Don't update dependencies incidentally.
2. Add a nonempty heading of the form `## 0.2.0-rc.1` to CHANGELOG.md with user impact and migration notes. Release notes are extracted from that section. Update docs and verify the [acceptance checks](acceptance.md).
3. Run `make install && make verify`, then `python3 scripts/version.py v0.2.0-rc.1` for that example. Inspect target/dist, verify the extracted app on a real Mac, review the diff and merge. Use the actual version in all commands.
4. Check out the clean merged default-branch commit. With explicit owner authorization only, create and push **one** annotated tag. For the first stable release:

```sh
git switch main
git pull --ff-only origin main
test -z "$(git status --porcelain)" && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)"
python3 scripts/version.py v0.1.0
git tag -a v0.1.0 -m "Retto 0.1.0"
git push origin refs/tags/v0.1.0
```

Stop on any error. For a prerelease, after preparing and merging 0.2.0-rc.1 instead:

```sh
python3 scripts/version.py v0.2.0-rc.1
git tag -a v0.2.0-rc.1 -m "Retto 0.2.0-rc.1"
git push origin refs/tags/v0.2.0-rc.1
```

## Publication and recovery

The tag workflow checks the exact tag, default branch ancestry, SemVer and manifest equality. Two native jobs run the locked app checks, package and smoke-test their extracted ZIPs: `xcode-27` for arm64 and `macos-26-intel` for x86_64. Both must pass. The Ubuntu publishing job alone has contents write. It verifies both archive sets separately, then assembles two ZIPs, one architecture-selecting retto.rb and a combined SHA256SUMS. It checks the remote tag against HEAD, stages a draft, verifies uploaded GitHub SHA-256 digests and only then publishes. Prereleases are not latest. The Actions transfer artifact is replaceable on a full rerun; GitHub Release assets are never overwritten.

Inspect the workflow summary and the Releases tab. With gh authenticated for the intended repository, for example:

```sh
gh release view v0.1.0 --json tagName,isDraft,isPrerelease,assets
mkdir -p target/inspection
gh release download v0.1.0 --dir target/inspection
(cd target/inspection && shasum -a 256 -c SHA256SUMS)
```

Confirm the expected commit, asset names, stable/prerelease state, release notes and launch on supported hardware. Use a fresh inspection directory per download. Local checks do not verify GitHub permissions, Gatekeeper acceptance or deployment.

- Before publishing, retry transient runner failures on the same commit. If the runner image must change, first confirm the old run has stopped and no release or draft exists. Run the updated Release workflow from the default branch with the existing tag (for example, `gh workflow run release.yml --ref main -f tag=v0.1.0`). The tag must match the default branch version. The resolver pins the tagged commit for both native builds and publication; it never moves the tag. For an interrupted upload, rerun only the failed job so it reuses the exact archive. Matching draft assets are reused.
- A stale, mismatched or partial draft asset stops publication. Inspect it. Only with authorization remove the failed draft (never its tag), then retry if the commit is sound. Don't replace public assets.
- If publication might have succeeded, inspect first. A published release is immutable by policy. For faulty code, ship a new patch or prerelease version through review. Never move or delete a pushed tag.
- A Pages failure is independent. Check Pages source and environment branch policy and rerun the failed deploy after correction.

## Context7

Add the public GitHub repository to [Context7](https://context7.com/dashboard) once. Store its API key as the `CONTEXT7_API_KEY` GitHub Actions repository secret. The root `context7.json` excludes maintainer material and keeps the README, actions, configuration and performance guides.

After the Release workflow succeeds, Refresh Context7 requests a reindex of the default branch. It runs independently of publication. To retry or refresh after setup, run `gh workflow run context7.yml --ref main`. A successful request starts indexing; check Context7 for completion.

## Homebrew cask

`make package` generates two recipes from the exact version and ZIP digest. Both install Retto.app and use Homebrew’s binary stanza to link the bundled CLI into the Homebrew prefix. A cask-managed installation needs no additional CLI install. Do not mix a manual install with a cask in the same location.

- `target/homebrew/Casks/retto.rb` uses an absolute file URL for testing the local ZIP. Keep the ZIP in place. Never publish this recipe.
- `target/dist/retto.rb` from a local build references the matching single-architecture GitHub Release ZIP. The publish job replaces the two build recipes with one cask that selects the correct URL and checksum for the Mac. It only works after that release exists. No public tap is automatically created.

To test in a clean Homebrew installation with no existing Retto app or CLI, review the generated file, then create a local tap once and copy in the recipe:

```sh
brew tap-new local/retto
tap="$(brew --repository local/retto)"
mkdir -p "$tap/Casks"
cp target/homebrew/Casks/retto.rb "$tap/Casks/retto.rb"
brew install --cask local/retto/retto
retto --version
```

If Homebrew requests trust, review the recipe first and authorize only that cask. For a published build use the verified release’s `retto.rb` instead of the local file. Run `brew uninstall --cask local/retto/retto` to remove a test install. Don't force an overwrite of an existing installation.

The [public tap](https://github.com/n1snt/homebrew-tap) checks for newer stable releases hourly. To sync immediately, run `gh workflow run update.yml --repo n1snt/homebrew-tap`. Its own workflow validates GitHub asset digests, both ZIPs, the checksum file and a reviewed cask template before committing. Verify the tap cask matches the released file before advertising an update. No central Homebrew registry is modified. Ad-hoc signing checks bundle integrity, not publisher identity. Developer ID signing and Apple notarization require separate owner credentials and are not performed by this workflow.
