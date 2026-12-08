import { mkdir, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
const root = fileURLToPath(new URL("./", import.meta.url));
await mkdir(join(root, "compiled"), { recursive: true });
for (const variant of ["empty", "B0", "J"]) {
  const entry = join(root, "entry-" + variant + ".ts");
  await writeFile(
    entry,
    variant === "empty"
      ? ""
      : `import {main} from "./main.ts"; await main("${variant}");`,
  );
  const out = join(
    root,
    "compiled",
    variant + (process.platform === "win32" ? ".exe" : ""),
  );
  if (
    spawnSync("bun", ["build", "--compile", entry, "--outfile", out], {
      stdio: "inherit",
    }).status !== 0
  )
    throw Error("compile failed");
}
