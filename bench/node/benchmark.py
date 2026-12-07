"""Authoritative Linux benchmark; all child commands use the fixed fixture datasets."""
import json, os, pathlib, platform, shlex, subprocess, tempfile
ROOT=pathlib.Path(__file__).resolve().parent
OUT=ROOT/"results"
OUT.mkdir(exist_ok=True)
ENV=os.environ.copy()
ENV.update(BENCH_DATASETS=str(ROOT/"datasets"), BENCH_CONFORMANCE=str(ROOT.parent.parent/"testdata/conformance"), BENCH_COMMIT=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip())
RESULT=OUT/"benchmark.jsonl"
RESULT.write_text("")
def record(data):
    data = {"commit":ENV["BENCH_COMMIT"],"hostArch":platform.machine(),**data}
    with RESULT.open("a",encoding="utf-8") as f: f.write(json.dumps(data)+"\n")
    print(json.dumps(data),flush=True)
def call(cmd, **kw):
    return subprocess.run([str(x) for x in cmd],env=ENV,check=True,text=True,**kw)
def metric(cmd):
    return json.loads(call(cmd,stdout=subprocess.PIPE).stdout.strip().splitlines()[-1])
def timed(cmd):
    with tempfile.TemporaryDirectory() as d:
        output=pathlib.Path(d)/"time.txt"
        run=call(["/usr/bin/time","-v","-o",output,*cmd],stdout=subprocess.PIPE)
        rss=int(next(line.split(":")[-1].strip() for line in output.read_text().splitlines() if "Maximum resident set size" in line))
        return rss,run.stdout
def cold(cmd):
    with tempfile.TemporaryDirectory() as d:
        path=pathlib.Path(d)/"cold.json"
        call(["hyperfine","--warmup","3","--runs","30","--export-json",path,shlex.join(map(str,cmd))],stdout=subprocess.DEVNULL)
        return json.loads(path.read_text())["results"][0]
def cli(runtime,mode,variant,set="D1",transport="fs"):
    return [*runtime,mode,variant,set,transport]
def decode(runtime,variant,transport="fs"):
    row=metric(cli(runtime,"decode",variant,transport=transport))
    record(row);return row
def binaries():
    dist=ROOT.parent.parent/"packages/bundle-parser/dist"
    record({"mode":"size","file":"package dist","bytes":sum(p.stat().st_size for p in dist.rglob("*") if p.is_file())})
    for item in [ROOT/"compiled"/name for name in ["empty","B0","J"]]:
        record({"mode":"compiled-size","file":item.name,"bytes":item.stat().st_size,"deltaBytes":item.stat().st_size-(ROOT/"compiled"/"empty").stat().st_size})
server=subprocess.Popen([os.environ["NODE26"],str(ROOT/"server.ts")],env=ENV,stdout=subprocess.PIPE,text=True)
try:
    if server.stdout.readline().strip()!="ready":raise RuntimeError("fixture server failed")
    runtimes={"node24":[os.environ["NODE24"],str(ROOT/"run.ts")],"node26":[os.environ["NODE26"],str(ROOT/"run.ts")],"bun":["bun",str(ROOT/"run.ts")]}
    chosen=["B0","J"]
    for name,runtime in runtimes.items():
        ENV["BENCH_RUNTIME_MATRIX"]=name
        baseline=metric(cli(runtime,"differential","B0"))
        streamed=metric(cli(runtime,"differential","J"))
        if baseline["hash"]!=streamed["hash"]:raise RuntimeError(f"differential mismatch {name}")
        record(baseline);record(streamed)
    call(["bun",str(ROOT/"compile.ts")])
    binaries()
    for name,runtime in {**runtimes,"compiled":None}.items():
        ENV["BENCH_RUNTIME_MATRIX"]=name
        base=[str(ROOT/"compiled/empty")] if runtime is None else [runtime[0],"-e",""]
        baseline_rss,_=timed(base); baseline_cold=cold(base)
        record({"mode":"baseline","runtime":name,"rssKiB":baseline_rss,"coldMedianMs":baseline_cold["median"]*1000})
        for variant in chosen:
            rt=[str(ROOT/"compiled"/variant)] if runtime is None else runtime
            if runtime is None and not pathlib.Path(rt[0]).exists():continue
            try: cm=cold(cli(rt,"cold",variant))
            except subprocess.CalledProcessError:
                if name!="compiled":raise
                record({"mode":"compiled-failure","variant":variant,"stage":"cold"})
                continue
            record({"mode":"cold","runtime":name,"variant":variant,"medianMs":cm["median"]*1000,"incrementMs":(cm["median"]-baseline_cold["median"])*1000,"samples":cm["times"]})
            for transport in ["fs","identity","gzip"]:
                try: decode(rt,variant,transport)
                except subprocess.CalledProcessError:
                    if name!="compiled":raise
                    record({"mode":"compiled-failure","variant":variant,"transport":transport})
                    continue
                for set in ["D1","D2","D3"]:
                    try: rss,out=timed(cli(rt,"rss",variant,set,transport))
                    except subprocess.CalledProcessError:
                        if name!="compiled":raise
                        record({"mode":"compiled-failure","variant":variant,"transport":transport,"set":set,"stage":"rss"})
                        continue
                    row=json.loads(out.strip().splitlines()[-1])
                    record({**row,"runtimeMatrix":name,"rssKiB":rss,"rssIncrementKiB":rss-baseline_rss})
    ENV["BENCH_RUNTIME_MATRIX"]="node26"
    for variant in ["B0","J"]:
        record(metric(cli(runtimes["node26"],"sync",variant,transport="gzip")))
finally:
    server.terminate()
    server.wait()
