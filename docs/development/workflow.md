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
release tarball in separate jobs, then runs npm publish ./package/\*.tgz --dry-run --access public.
The leading ./ is required to distinguish a local tarball from npm's GitHub
user/repository shorthand.

The parser release workflow prepares an immutable tarball before the
separate publish job. Configure the GitHub environment named npm with
required reviewers before authorizing a first tag. Only the publish job
has OIDC id-token write permission. The package has no runtime dependencies.

Maintainer prerequisites before a separately authorized publish:

- Verify ownership of the @hitokoto npm scope and permission to publish
  the package as public. npm registry returned 404 for this new name during
  P7; the first publish may need an organization-authorized granular
  access token with package creation/write and automation/2FA permission.
  If needed, store it as the **npm environment secret NPM_TOKEN**, not in
  repository files or chat. Remove it after bootstrap.
- Configure npm trusted publishing for @hitokoto/bundle-parser after the
  package exists (npm CLI >=11.5.1, Node >=22.14; workflow uses Node26);
  GitHub organization hitokoto-osc, repository sentence-generator,
  workflow filename release-bundle-parser-js.yml, environment npm.
  Newly configured trusted publishers must successfully publish within
  npm's configuration expiry period. Use the package owner's npm settings.
- Confirm npm's public package/repository provenance prerequisites and
  require explicit approval for each release. The configured publish command
  is npm publish --provenance --access public, with trusted publishing
  preferred and the first-release secret only as an optional fallback.

See [npm trusted publishing](https://docs.npmjs.com/trusted-publishers/) and
[npm provenance](https://docs.npmjs.com/generating-provenance-statements/).
Do not publish, push a release tag or configure credentials during P7.
