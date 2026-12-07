"""Five fresh Linux processes per case, package-load baseline, strict P6 RSS gates."""
import json
import os
import pathlib
import statistics
import subprocess
import sys
import tempfile

runner = pathlib.Path(__file__).with_name("memory-runner.mjs")
runtime = sys.argv[1]
dataset = pathlib.Path(sys.argv[2]).resolve()
cases = [("load", "D1"), ("B0", "D1"), ("J", "D1"), ("B0", "D3"), ("J", "D3")]
samples = {f"{mode}-{data}": [] for mode, data in cases}
counts = {}
env = {**os.environ, "LC_ALL": "C"}
for _ in range(5):
    for mode, data in cases:
        with tempfile.TemporaryDirectory() as tmp:
            output = pathlib.Path(tmp) / "rss.txt"
            proc = subprocess.run(
                ["/usr/bin/time", "-v", "-o", str(output), runtime, str(runner), mode, str(dataset / data)],
                check=True, capture_output=True, text=True, env=env,
            )
            rss = int(next(line.split(":")[-1] for line in output.read_text().splitlines()
                           if "Maximum resident set size" in line))
            samples[f"{mode}-{data}"].append(rss)
            if mode != "load":
                result = json.loads(proc.stdout)
                assert result["count"] == {"D1": 11308, "D3": 226160}[data], result
                assert result["length"] == {"D1": 272508, "D3": 5450160}[data], result
                counts[data] = result
median = {key: statistics.median(values) for key, values in samples.items()}
baseline = median["load-D1"]
increment = {key: value - baseline for key, value in median.items()}
assert increment["B0-D1"] > 0 and increment["B0-D3"] > 0, increment
ratio_d1 = increment["J-D1"] / increment["B0-D1"]
ratio_d3 = increment["J-D3"] / increment["B0-D3"]
growth = increment["J-D3"] - increment["J-D1"]
record = {
    "runtime": subprocess.check_output([runtime, "--version"], text=True).strip(),
    "samplesKiB": samples, "medianKiB": median, "baselineKiB": baseline,
    "incrementKiB": increment, "ratioD1": ratio_d1, "ratioD3": ratio_d3,
    "growthKiB": growth, "counts": counts,
    "passed": ratio_d3 <= 0.25 and growth <= 4096,
}
print(json.dumps(record), flush=True)
assert record["passed"], f"RSS gate failed: D3 ratio {ratio_d3:.3f}, D3-D1 {growth} KiB"
