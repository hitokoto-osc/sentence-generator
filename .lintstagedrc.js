export default {
  "*.rs": () => [
    "cargo +nightly fmt --all",
    "cargo clippy --workspace --all-targets --all-features",
  ],
  "*.{md,toml,yml,yaml,js,ts,json}": (files) => {
    const handwritten = files.filter(
      (file) =>
        !file.replaceAll("\\", "/").includes("/bindings/") &&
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
