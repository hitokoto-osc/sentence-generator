# Workflow

Build and test with the pinned stable toolchain; format using nightly:

```sh
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace --all-features
```

Stage explicit paths only; each Conventional Commit has one purpose and builds.
Run hooks through pnpm. CI tests Windows, Linux and macOS; only publish when authorized.

## Node parser release (authorization required)

Parser tags are exactly `bundle-parser-js-v<package.version>` (for example
`bundle-parser-js-v0.1.0`). Never start a parser tag with v: the generator
release workflow matches v\*. The release tag validator requires the
package.json version to match. CI simulates both tag prefixes without
creating any tags, builds the package, checks the npm pack dry-run list,
installs the actual tarball offline in a disposable consumer, and checks
runtime exports and TypeScript declarations. CI also uploads and downloads the
release tarball in separate jobs, then runs npm publish ./package/\*.tgz --dry-run --offline --access public.
The offline dry-run validates the artifact and CLI path without requiring
the version to be absent from npm; the real publish still checks online.
The leading ./ is required to distinguish a local tarball from npm's GitHub
user/repository shorthand.

The parser release workflow prepares an immutable tarball before the
separate publish job. Only the publish job has OIDC id-token write
permission and uses the GitHub environment named npm. The package has
no runtime dependencies.

Version 0.1.0 was published with provenance in
[release run 47972347008](https://github.com/hitokoto-osc/sentence-generator/actions/runs/47972347008).
The maintainer configured npm trusted publishing for @hitokoto/bundle-parser
(GitHub owner hitokoto-osc, repository sentence-generator, workflow
release-bundle-parser-js.yml, environment npm). The one-time bootstrap
token was revoked and its NPM_TOKEN environment secret removed.

For each subsequent separately authorized release, ensure package.json
has the intended version, CI is green, and push the matching
`bundle-parser-js-vX.Y.Z` tag. The workflow obtains its short-lived
credentials from npm trusted publishing, not a configured token, and
publishes with `npm publish ./package/*.tgz --provenance --access public`.
No NPM_TOKEN or NODE_AUTH_TOKEN setup is needed. Keep the trusted publisher
configuration active; check the package owner's npm settings if an
unused configuration expires. Trusted publishing requires npm >=11.5.1
and Node >=22.14. The workflow uses Node 26 (the successful first release
ran npm 11.20.0) and checks the npm minimum before publishing.

First-release pitfalls (resolved):

- Keep the leading ./ in the tarball argument. Without it, npm interpreted
  package/name.tgz as GitHub shorthand rather than a local file. The CI
  download-and-publish dry-run now checks this path before release.
- EOTP during the bootstrap publish meant npm required two-factor
  verification; the first automation token did not permit bypass.
  The maintainer supplied an appropriately authorized bootstrap token
  for the first successful publish, then revoked it. Subsequent releases
  use OIDC trusted publishing, so do not reintroduce a long-lived token.

See [npm trusted publishing](https://docs.npmjs.com/trusted-publishers/) and
[npm provenance](https://docs.npmjs.com/generating-provenance-statements/).
Only publish or push release tags when explicitly authorized.

## Release changelogs

The repository's shared cliff.toml groups Conventional Commits with scopes,
GitHub author names and PR links. Non-conventional messages and release
bump/writeback commits are omitted; breaking changes are retained. The
generator matches only v[0-9]_ tags and records history in [CHANGELOG.md](../../CHANGELOG.md).
The npm parser matches bundle-parser-js-v_ tags, limits commits to
packages/bundle-parser/\*\*, and records history in its
[CHANGELOG.md](../../packages/bundle-parser/CHANGELOG.md). CI renders both
histories offline from a full checkout and tests the section insertion.

Release workflows render only the current tag's section using the full
history and tags, with GitHub metadata. They then fetch current master,
verify that the tagged commit is an ancestor, prepend the section to its
respective changelog, and push only that changelog with the workflow's
contents-write GitHub token. No release tag is moved and no force push is
used. Existing identical sections are not inserted twice; a conflicting
section or concurrent master update fails rather than overwriting work.
The same rendered section becomes the GitHub Release body.

Generator releases still publish the five binary archives, SHA256SUMS
(also named checksums.txt for compatibility), and the multi-architecture
Docker image. The parser's GitHub release job runs only after its npm publish
succeeds and does not replace the generator's latest GitHub release. If
parser changelog/release recording fails after successful npm publication,
rerun only the failed job: npm versions cannot be republished.
