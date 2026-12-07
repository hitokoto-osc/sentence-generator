"""Compile the package and execute its binary with no adjacent node_modules."""
import os
import pathlib
import shutil
import subprocess
import tempfile

root = pathlib.Path(__file__).resolve().parents[3]
entry = root / "packages/bundle-parser/test/compiled-smoke.mjs"
with tempfile.TemporaryDirectory() as directory:
    temp = pathlib.Path(directory)
    fixture = temp / "fixture"
    (fixture / "sentences").mkdir(parents=True)
    for name in ["version.json", "categories.json"]:
        shutil.copyfile(root / "crates/bundle-schema/tests/fixtures" / name, fixture / name)
    shutil.copyfile(root / "crates/bundle-parser/tests/fixtures/d.json", fixture / "sentences/d.json")
    name = "smoke.exe" if os.name == "nt" else "smoke"
    compiled = temp / name
    subprocess.run(["bun", "build", "--compile", str(entry), "--outfile", str(compiled)], check=True, cwd=root)
    run = temp / "isolated"
    run.mkdir()
    binary = run / name
    shutil.copy2(compiled, binary)
    assert not (run / "node_modules").exists()
    subprocess.run([str(binary), str(fixture)], cwd=run, check=True)
