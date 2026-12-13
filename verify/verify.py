"""Reproduce the whole-library comparison on Linux x86-64 with F16C."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import xml.etree.ElementTree as ET
from nnpack import inference

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
API = json.loads((HERE/"contract.json").read_text())


def run(*cmd, **kw):
    subprocess.run(cmd, check=True, **kw)


def capture(*cmd):
    return subprocess.check_output(cmd, text=True).strip()


def sources(cache, work):
    deps = json.loads((HERE/"dependencies.json").read_text())
    result = {}
    for name, (project, pin) in deps.items():
        repo = cache/name
        if not (repo/".git").exists():
            repo.mkdir(parents=True, exist_ok=True)
            run("git","init","-q",repo)
        if subprocess.run(["git","-C",repo,"cat-file","-e",pin+"^{commit}"],stderr=subprocess.DEVNULL).returncode:
            run("git","-C",repo,"fetch","--depth=1","https://github.com/"+project+".git",pin)
        tree=work/name
        tree.mkdir()
        archive=work/"source.tar"
        run("git","-C",repo,"archive","--output",archive,pin)
        run("tar","xf",archive,"-C",tree)
        result[name]=tree
    return result


def test_upstream(src, gt, lib, work, jobs):
    objdir=work/"obj"
    objdir.mkdir()
    tests=sorted((src/"test").glob("*.cc"))
    suites=[f.stem for f in tests if f.stem!="tables"]
    def compile_file(p):
        obj=objdir/(p.stem+".o")
        run("g++","-std=c++17","-O2","-pthread","-I"+str(ROOT/"include"),
            "-I"+str(src/"test"),"-I"+str(gt),"-I"+str(gt/"include"),"-c",p,"-o",obj)
        return obj
    with ThreadPoolExecutor(jobs) as pool:
        objects=list(pool.map(compile_file,tests+[gt/"src/gtest_main.cc",gt/"src/gtest-all.cc"]))
    exe=work/"upstream-tests"
    run("g++","-pthread",*objects,lib,"-ldl","-lm","-o",exe)
    xml=work/"tests.xml"
    with (work/"upstream-tests.log").open("w") as log:
        status=subprocess.run([exe,"--gtest_output=xml:"+str(xml)],stdout=log)
    if status.returncode:
        raise RuntimeError((work/"upstream-tests.log").read_text()[-4000:])
    root=ET.parse(xml).getroot()
    count=sum(len(re.findall(r'^TEST\(',p.read_text(),re.M)) for p in tests)
    assert len(suites)==7 and int(root.attrib["tests"])==count and count>0
    assert root.attrib["failures"]==root.attrib["errors"]==root.attrib["disabled"]=="0"
    return {"sources":suites,"passed":count,"disabled":0}


def compare(mode, upstream, lib, work):
    flags={"portable":["-DFP16_USE_NATIVE_CONVERSION=0"],
           "native":["-mf16c"],
           "intrinsic":["-mf16c","-DFP16_USE_FLOAT16_TYPE=0","-DFP16_USE_FP16_TYPE=0"]}[mode]
    cc=["gcc","-O2","-std=c11","-fno-fast-math","-ffp-contract=off",*flags]
    obj=work/(mode+".o")
    exe=work/mode
    run(*cc,"-I"+str(upstream/"include"),"-c",HERE/"oracle.c","-o",obj)
    run(*cc,"-I"+str(ROOT/"include"),HERE/"compare.c",obj,lib,"-pthread","-lm","-ldl","-o",exe)
    start=time.monotonic()
    run(exe)
    return {"ieee_narrow_inputs":2**32,"alt_narrow_inputs":2**32 if mode=="portable" else 0,
            "widen_inputs_per_function":65536,"widen_functions":4,
            "native_rounding_mode_probes":0 if mode=="portable" else 28,
            "seconds":round(time.monotonic()-start,3)}


def bitcasts(src, rust_so, work):
    so=work/"cref.so"
    run("gcc","-O2","-shared","-fPIC","-I"+str(src/"include"),HERE/"oracle.c","-o",so)
    results={}
    for n in (32,64):
        move, arg, ret=("movd","edi","eax") if n==32 else ("movq","rdi","rax")
        for suffix,operands in [("from_bits",f"xmm0,{arg}"),("to_bits",f"{ret},xmm0")]:
            name=f"fp{n}_"+suffix
            for prefix,image in [("ref_",so),("",rust_so)]:
                asm=capture("objdump","-d","-Mintel","--no-show-raw-insn","--disassemble="+prefix+name,image)
                instructions=[" ".join(i.split()) for i in re.findall(r'^\s*[a-f0-9]+:\s+(.+)$',asm,re.M)]
                if instructions[:1]==["endbr64"]:
                    instructions=instructions[1:]  # CET entry marker preserves data registers
                if instructions!=[f"{move} {operands}","ret"]:
                    raise ValueError((name,instructions))
            results[name]=dict(bits=n,instructions=[f"{move} {operands}","ret"])
    return results


def main():
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--cache",type=Path,default=Path.home()/".cache/fp16-port")
    cli.add_argument("--jobs",type=int,default=4)
    cli.add_argument("--report",type=Path,required=True)
    args=cli.parse_args()
    if " f16c " not in Path("/proc/cpuinfo").read_text() or not sys.platform.startswith("linux"):
        cli.error("full native-profile run requires Linux x86-64 with F16C")
    result={"upstream":API["pin"],"rustc":capture("rustc","-V"),"gcc":capture("gcc","-dumpfullversion")}
    with tempfile.TemporaryDirectory() as tmp:
        work=Path(tmp)
        trees=sources(args.cache.resolve(),work)
        src=trees["fp16"]
        headers=sorted((src/"include").rglob("*.h"))
        names=sorted(re.findall(r"static inline \w+ (\w+)\(","".join(p.read_text() for p in headers)))
        assert names==API["functions"]
        assert sorted(str(p.relative_to(ROOT/"include")) for p in (ROOT/"include").rglob("*.h"))==API["headers"]
        run("cargo","build","--locked","--release","--target-dir",work/"target",cwd=ROOT)
        release=work/"target/release"
        lib=release/"libfp16_port.a"
        symbols={line.split()[-1] for line in capture("nm","-D","--defined-only",release/"libfp16_port.so").splitlines()}
        assert set(names)<=symbols
        result["functions"]=names
        result["bitcasts"]=bitcasts(src,release/"libfp16_port.so",work)
        with ThreadPoolExecutor(4) as pool:
            suite=pool.submit(test_upstream,src,trees["googletest"]/"googletest",lib,work,args.jobs)
            jobs={mode:pool.submit(compare,mode,src,lib,work) for mode in ["portable","native","intrinsic"]}
            baseline=inference(trees,src,work/"baseline",args.jobs)
            actual=inference(trees,ROOT,work/"replacement",args.jobs)
            assert baseline==actual and len(actual)==3312
            compile_commands=(work/"replacement/compile_commands.json").read_text()
            assert str(src/"include") not in compile_commands and str(ROOT/"include") in compile_commands
            result["nnpack"]={"pin":API["nnpack"],"build":"complete scalar backend",
                              "api":"nnp_fully_connected_inference_f16f32","calls":64,
                              "outputs":len(actual)//4,"equal_bytes":len(actual),
                              "sha256":hashlib.sha256(actual).hexdigest()}
            result["profiles"]={k:f.result() for k,f in jobs.items()}
            result["upstream_tests"]=suite.result()
    args.report.write_text(json.dumps(result,indent=2)+"\n")
    print("Whole-library checks passed:",args.report)


if __name__=="__main__":
    main()
