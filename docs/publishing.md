# Publishing qrcheck

[crates.io](https://crates.io/crates/qrcheck) and [npm](https://www.npmjs.com/package/qrcheck) both trust the GitHub Actions workflow `release.yml` in `vividqr/qrcheck`. The first release is complete. Future releases use OIDC with no stored publishing tokens. If the repository or workflow is renamed, update both registry configurations before releasing.

## Stable releases

Update Cargo.toml, Cargo.lock and docs/release.md. Run `python3 scripts/sync-metadata.py` and commit the updated manifests together. The opening paragraph of README.md supplies both registry descriptions. The npm build copies the complete README and Cargo uses it directly. Registry pages refresh when a version is published. Run CI on main. Push an annotated tag matching the Cargo version, for example `v0.1.1`.

The [release workflow](../.github/workflows/release.yml) checks the version, tests the project, builds and smoke-tests five native binaries and publishes a GitHub Release with checksums. Independent npm and crates.io jobs use short-lived credentials issued through GitHub OIDC. If one fails, fix the account configuration and rerun only failed jobs. Never move a published tag.

The [Homebrew tap](https://github.com/vividqr/homebrew-tap/actions/workflows/update.yml) checks for new stable releases every six hours and supports manual dispatch. The [GitHub Action](https://github.com/vividqr/qrcheck-action) follows the latest stable binary unless pinned. Changes to the action wrapper itself use its own version and [Marketplace release process](https://docs.github.com/en/actions/how-tos/create-and-publish-actions/publish-in-github-marketplace).

## Verify a release

Check the archive checksums, then run each installer in a clean environment. Allow time for registry processing. Confirm the public version before retrying an upload.

```sh
npm view qrcheck version
npx --yes qrcheck@latest --version
cargo install qrcheck --locked --root ./target/release-check
./target/release-check/bin/qrcheck tests/fixtures/static-clean.png
brew test vividqr/tap/qrcheck
```
