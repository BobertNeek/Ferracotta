# Releasing the three Ferracotta crates

Publish all three crates to crates.io from this repository only. Keep
registry publication disabled in private copies embedded in other projects.

## Check a candidate without publishing

Prepare all three crates and their internal dependency requirements at the
same version. Keep the migration notes, [host examples](embedding.md),
[installation guide](../README.md) and packaged READMEs in sync.
Compare public APIs with the crates.io sources. The 0.1.0 packages record
[96edcbd2](https://github.com/BobertNeek/Ferracotta/commit/96edcbd2a74537022f6bbac101f79bfc8c8859ec)
and the historical tag points to a different commit. Leave that tag intact.

Run these commands on a clean commit with Python 3.11+, the pinned Rust
toolchain, [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit)
and the native Bevy build dependencies installed. They do not upload crates.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
python scripts/test_check_release.py
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cargo package --workspace --locked --list
python scripts/check_release.py --test
cargo publish --workspace --locked --dry-run
```

The check compares the unpacked sources with tracked files and verifies
version requirements, license files and Cargo's source revision for every
archive. Each packaged lock entry must match a registry source, version and
checksum in the audited workspace lock or the exact checksum of a sibling
crate built in the same run. This allows yank checks before the sibling
versions exist on crates.io. The advisory scan also runs on every archive.
The check tests the archives as a separate workspace, verifies the version
reported by both launchers and compiles both Tidepool menus against the
local release candidates. Missing repository-only
fixtures must fail the test. Check the actual list for unintended artwork,
credentials, machine paths and private data. Review unmaintained dependencies
separately. Vulnerabilities, unsound packages and yanked versions fail CI.

## Configure access

Use [crates.io Trusted Publishing](https://crates.io/docs/trusted-publishing)
for each crate. Register GitHub owner `BobertNeek`, repository `Ferracotta`,
workflow filename `publish.yml` and environment `crates-io`. The workflow
uses a temporary OIDC credential and does not need a repository API token.
Keep required approval and the version-tag restriction on that environment.
For a single maintainer, self-review must be available for the manual approval.
Keep admin bypass disabled. Protect matching version tags against updates
and deletion with a [tag ruleset](https://github.com/BobertNeek/Ferracotta/rules/30072147).
Confirm the tag name and commit before pushing it.

Review owners, MFA and recovery access before releasing. Retire unused
publishing tokens. Consider trusted-only mode after confirming a successful
trusted release and a recovery path.

## Authorize a release

Only after approval, create a new annotated version tag such as `v0.2.0`
on the reviewed commit on main. Never retarget a published tag. Select the
tag in **Actions → Publish crates → Run workflow** and enter the same full tag
as confirmation. Pushing a branch or tag alone cannot publish.

The read-only job checks tag identity and main ancestry, runs CI, audits
the archives and performs a full Cargo dry run. Review the printed SHA-256
checksums and commit before approving the protected job. A fresh runner
repackages and compares all checksums before requesting an OIDC token.
The upload skips a second compilation so dependency build scripts do not
run with that token. Cargo publishes the workspace in dependency order.

If an upload is interrupted, check which versions reached the registry
before attempting recovery. Published versions cannot be overwritten.
Keep working releases available while investigating.

Include links to the [Code signing policy](code-signing.md) and
[uninstall instructions](studio.md#uninstall-studio) on each desktop download
page. Report the signature status of the actual files in that release.

## Verify after publication

Wait for all three versions to appear in the registry. For version 0.2.0,
use a clean install directory and an empty Cargo target directory. Check
that both launchers were installed and report the intended version.

```sh
cargo install --locked --version '=0.2.0' --root ./target/registry-check ferracotta
./target/registry-check/bin/ferracotta --version
./target/registry-check/bin/ferracotta-studio --version
python scripts/starter.py --registry
```

After verification, remove the test installation with
`cargo uninstall --root ./target/registry-check ferracotta`.

The starter builds the two menus against the registry with no local patches.
Its output directory must be free of an earlier starter archive. Test Studio
and the two menus before distributing desktop downloads. Update the source
installation notes and link the new release only once it exists.

## Check the public downloads and screenshots

Download the release archives and verify each against `SHA256SUMS`. Run
both launchers from the extracted package and compare `--version`,
`--list-parts` and each featured starter’s `--inspect` digest with a fresh
local build. Check the example ZIP on Pages against `examples/creatures`.

Use the packaged CLI’s `--capture` and `--capture-showcase` options for
the screenshots and animated tour. Check the README, Studio and embedding
guides, sample gallery and Pages on desktop and mobile. GitHub stores the
repository social preview separately. If `docs/social-preview.png` changes,
upload it under repository **Settings → General → Social preview** as well.
