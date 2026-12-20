# Publishing qrcheck

## First registry release

Use the repository root on the reviewed main commit. The original v0.1.0 tag predates the package manifests. Its release archives supply the binaries. The Rust scanner source is the same.

1. Authenticate locally with `cargo login` and `npm login`. Keep credentials out of Git and logs.
2. Run `cargo publish --locked` once for the first crates.io publication. Configure the crate's [trusted publisher](https://crates.io/docs/trusted-publishing) for GitHub Actions, repository `slawekradzyminski/qrcheck`, workflow `release.yml`, without an environment.
3. Prepare the npm package and verify the installed executable before publishing.

```sh
gh release download v0.1.0 -D target/npm-release-0.1.0
python3 npm/prepare.py target/npm-release-0.1.0 0.1.0
bash npm/test-pack.sh
cd npm
npm publish --access public
npm trust github qrcheck --repo slawekradzyminski/qrcheck --file release.yml --allow-publish
```

Complete npm's account verification prompts. The first publication and publisher registration are separate steps. Check both package pages before announcing availability.

## Subsequent stable releases

Update Cargo.toml, Cargo.lock, npm/package.json and docs/release.md in one reviewed commit. Run CI on main. Push an annotated tag matching the Cargo version, for example `v0.1.1`.

The [release workflow](../.github/workflows/release.yml) checks the version, tests the project, builds and smoke-tests five native binaries and publishes a GitHub Release with checksums. Independent npm and crates.io jobs use short-lived credentials issued through GitHub OIDC. Both registries must trust the workflow first. If one fails, fix the account configuration and rerun only failed jobs. Never move a published tag.

The [Homebrew tap](https://github.com/slawekradzyminski/homebrew-tap/actions/workflows/update.yml) checks for new stable releases every six hours and supports manual dispatch. The [GitHub Action](https://github.com/slawekradzyminski/qrcheck-action) follows the latest stable binary unless pinned. Changes to the action wrapper itself use its own version and [Marketplace release process](https://docs.github.com/en/actions/how-tos/create-and-publish-actions/publish-in-github-marketplace).
