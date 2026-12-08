"""Run the CommonJS consumer or compile both ESM and CJS consumers in isolation."""
import argparse
import os
import pathlib
import shutil
import subprocess
import tempfile

root = pathlib.Path(__file__).resolve().parents[3]
entry = root / "packages/bundle-parser/test/compiled-smoke.mjs"
cjs_entry = root / "packages/bundle-parser/test/require-smoke.cjs"
parser = argparse.ArgumentParser()
parser.add_argument("--runtime", choices=["node", "bun"])
args = parser.parse_args()
with tempfile.TemporaryDirectory() as directory:
    temp = pathlib.Path(directory)
    fixture = temp / "fixture"
    (fixture / "sentences").mkdir(parents=True)
    for name in ["version.json", "categories.json"]:
        shutil.copyfile(root / "crates/bundle-schema/tests/fixtures" / name, fixture / name)
    shutil.copyfile(root / "crates/bundle-parser/tests/fixtures/d.json", fixture / "sentences/d.json")
    if args.runtime:
        subprocess.run([args.runtime, str(cjs_entry), str(fixture)], check=True, cwd=root)
    else:
        run = temp / "isolated"
        run.mkdir()
        assert not (run / "node_modules").exists()
        for label, source in [("esm", entry), ("cjs", cjs_entry)]:
            name = "smoke-" + label + (".exe" if os.name == "nt" else "")
            compiled = temp / name
            subprocess.run(["bun", "build", "--compile", str(source), "--outfile", str(compiled)], check=True, cwd=root)
            binary = run / name
            shutil.copy2(compiled, binary)
            subprocess.run([str(binary), str(fixture)], cwd=run, check=True)
