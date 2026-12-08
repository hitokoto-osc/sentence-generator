export default {
  "*.rs": () => [
    "cargo +nightly fmt --all",
    "cargo clippy --workspace --all-targets --all-features",
  ],
  "*.{md,toml,yml,yaml,js,mjs,cjs,ts,json}": (files) => {
    const handwritten = files.filter(
      (file) =>
        !file.replaceAll("\\", "/").includes("/bindings/") &&
        !file
          .replaceAll("\\", "/")
          .endsWith("/packages/bundle-parser/src/types.ts") &&
        !file.replaceAll("\\", "/").includes("/tests/fixtures/") &&
        !file.replaceAll("\\", "/").includes("/testdata/conformance/") &&
        !file.endsWith(".toml") &&
        !file.endsWith("pnpm-lock.yaml"),
    );
    return handwritten.length
      ? [
          "prettier --write " +
            handwritten.map((file) => JSON.stringify(file)).join(" "),
        ]
      : [];
  },
};
