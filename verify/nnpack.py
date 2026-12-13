"""Build and exercise the same unmodified NNPACK with either FP16 provider."""
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent

def inference(sources, provider, build, jobs=4):
    options = {"NNPACK_SOURCE_DIR":sources["nnpack"], "FP16_SOURCE_DIR":provider}
    for name in ("psimd", "fxdiv", "pthreadpool", "cpuinfo"):
        options[name.upper()+"_SOURCE_DIR"] = sources[name]
    subprocess.run(["cmake", "-S", HERE/"consumer", "-B", build,
                    "-DCMAKE_BUILD_TYPE=Release", "-DNNPACK_BACKEND=scalar",
                    "-DNNPACK_BUILD_TESTS=OFF", "-DNNPACK_LIBRARY_TYPE=static",
                    "-DFP16_BUILD_TESTS=OFF","-DFP16_BUILD_BENCHMARKS=OFF",
                    "-DCPUINFO_BUILD_PKG_CONFIG=OFF", "-DCMAKE_EXPORT_COMPILE_COMMANDS=ON",
                    *[f"-D{k}={v}" for k,v in options.items()]],check=True)
    subprocess.run(["cmake","--build",build,"--target","inference","-j",str(jobs)],check=True)
    return subprocess.check_output([build/"inference"])
