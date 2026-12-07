"""Run compiled engines outside the checkout, with no node_modules or native files."""
import json, os, pathlib, shutil, subprocess, tempfile
root=pathlib.Path(__file__).resolve().parent
env=os.environ.copy()
env.update(BENCH_DATASETS=str(root/"datasets"),BENCH_CONFORMANCE=str(root.parent.parent/"testdata/conformance"),BENCH_COMMIT=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip())
results=[]
for variant in ["J","N-obj","N-json","W-obj","W-json"]:
    build=subprocess.run(["bun",str(root/"compile.ts"),variant],env=env)
    row={"variant":variant,"platform":os.environ.get("RUNNER_OS"),"arch":os.environ.get("RUNNER_ARCH"),"compiled":build.returncode==0,"passed":False}
    if build.returncode==0:
        name=variant+(".exe" if os.name=="nt" else "")
        with tempfile.TemporaryDirectory() as d:
            binary=pathlib.Path(d)/name
            shutil.copy2(root/"compiled"/name,binary)
            try:
                con=subprocess.run([str(binary),"conformance",variant],cwd=d,env=env,capture_output=True,text=True,timeout=60)
                diff=subprocess.run([str(binary),"differential",variant,"D1","fs"],cwd=d,env=env,capture_output=True,text=True,timeout=60)
                row.update(passed=con.returncode==diff.returncode==0,output=con.stdout+diff.stdout,errors=con.stderr+diff.stderr)
                if row["passed"]:row["hash"]=json.loads(diff.stdout.strip().splitlines()[-1])["hash"]
            except subprocess.TimeoutExpired:row["errors"]="timeout"
    print(json.dumps(row),flush=True)
    results.append(row)
output=root/"results";output.mkdir(exist_ok=True)
(output/"smoke.jsonl").write_text("".join(json.dumps(x)+"\n" for x in results),encoding="utf-8")
expected=results[0].get("hash")
if not expected:raise RuntimeError("TS compiled smoke failed")
for row in results:
    if row["passed"] and row["hash"]!=expected:raise RuntimeError("compiled differential mismatch")
