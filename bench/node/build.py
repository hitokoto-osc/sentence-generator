"""Build the two prototype libraries with isolated dependency locks."""
import pathlib, shutil, subprocess, sys
root=pathlib.Path(__file__).resolve().parent
out=root/"generated";out.mkdir(exist_ok=True)
def run(*argv):subprocess.run(list(map(str,argv)),check=True)
def napi(http=False):
    crate=root/"napi"
    run("cargo","build","--locked","--release","--manifest-path",crate/"Cargo.toml",*(["--features","rust-http"] if http else []))
    if sys.platform=="win32":name="bundle_parser_bench_napi.dll"
    elif sys.platform=="darwin":name="libbundle_parser_bench_napi.dylib"
    else:name="libbundle_parser_bench_napi.so"
    shutil.copyfile(crate/"target/release"/name,out/("parser-http.node" if http else "parser.node"))
napi()
if "--http" in sys.argv:napi(True)
wasm=root/"wasm"
run("cargo","build","--locked","--release","--target","wasm32-unknown-unknown","--manifest-path",wasm/"Cargo.toml")
run("wasm-bindgen","--target","web","--out-dir",out,"--out-name","parser",wasm/"target/wasm32-unknown-unknown/release/bundle_parser_bench_wasm.wasm")
