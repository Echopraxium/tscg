#!/usr/bin/env python3
# memvirt/c-trial/run.py
# Author: Echopraxium with the collaboration of Claude AI
# Version: 0.1.0
"""Runs real C on tagged pointers. Needs clang and cargo. Tested on Linux only.

Each program is compiled twice: as usual, and with every memory access of its LLVM IR sent
through mv_check(). Correct programs must print the same thing; faulty ones must be stopped."""
import pathlib, re, subprocess, sys, time

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "target" / "trial"
DOOM = HERE.parents[2] / "projects" / "Doom-Generic" / "src"
FLAGS = ["-O1", "-fno-builtin", "-fno-vectorize", "-fno-slp-vectorize", "-w"]
SIZES = {"i8": 1, "i16": 2, "i32": 4, "i64": 8, "ptr": 8, "float": 4, "double": 8}
CALLS = {"malloc": "mv_malloc", "calloc": "mv_calloc", "realloc": "mv_realloc", "free": "mv_free",
         "memcpy": None, "memmove": None, "memset": None}

def instrument(ir):
    out, n = [], 0
    for line in ir.splitlines():
        m = (re.match(r"(\s+%\S+ = load (?:volatile )?)(\w+), ptr (%[\w.]+)(.*)", line)
             or re.match(r"(\s+store (?:volatile )?)(\w+) (?:.*), ptr (%[\w.]+)(, align.*)", line))
        if m:
            size, ptr = SIZES[m[2]], m[3]  # KeyError: a type this script does not know
            out.append(f"  %mv{n} = call ptr @mv_check(ptr {ptr}, i64 {size})")
            at = m.start(3)
            line = line[:at] + f"%mv{n}" + line[at + len(ptr):]
            n += 1
        elif re.match(r"\s+(%\S+ = load|store) ", line) and not re.search(r"ptr (@|getelementptr)", line):
            sys.exit(f"access not instrumented: {line}")
        line = re.sub(r"@llvm\.mem(cpy|move)\.p0\.p0\.i64", "@mv_memmove", line)
        line = re.sub(r"@llvm\.memset\.p0\.i64", "@mv_memset", line)
        for name, new in CALLS.items():
            if new:
                line = re.sub(rf"@{name}\(", f"@{new}(", line)
            elif re.search(rf"@{name}\(", line):
                sys.exit(f"libc call that would skip the checks: {name}")
        out.append(line)
    out.append("declare ptr @mv_check(ptr, i64)")
    seen, unique = set(), []
    for line in out:  # memcpy and memmove now share one declaration
        if line.startswith("declare"):
            key = re.search(r"@[\w.]+", line)[0]
            if key in seen:
                continue
            seen.add(key)
        unique.append(line)
    return "\n".join(unique) + "\n", n

def sh(*cmd):
    subprocess.run([str(c) for c in cmd], check=True)

def build(name, sources, defines=()):
    plain, tagged, count = OUT / name, OUT / f"{name}-tagged", 0
    flags = FLAGS + [f"-I{DOOM}", *defines]
    sh("clang", *flags, *sources, "-o", plain)
    files = []
    for s in sources:
        ll = OUT / f"{name}-{pathlib.Path(s).stem}.ll"
        sh("clang", *flags, "-S", "-emit-llvm", s, "-o", ll)
        ir, n = instrument(ll.read_text())
        ll.write_text(ir)
        files.append(ll)
        count += n
    lib = HERE / "target" / "release" / "libc_trial.a"
    sh("clang", "-O1", "-w", *files, lib, "-lpthread", "-ldl", "-lm", "-o", tagged)
    return plain, tagged, count

def run(exe, *args):
    t0 = time.perf_counter()
    r = subprocess.run([str(exe), *map(str, args)], capture_output=True, text=True)
    return r.returncode, r.stdout, time.perf_counter() - t0

def main():
    sh("cargo", "build", "-q", "--release", "--manifest-path", HERE / "Cargo.toml")
    OUT.mkdir(parents=True, exist_ok=True)
    P, failed = HERE / "programs", 0
    zone = [P / "zone.c", DOOM / "z_zone.c"]
    print("Correct programs: same output expected")
    for name, src in [("idioms", [P / "idioms.c"]), ("zone", zone)]:
        plain, tagged, n = build(name, src)
        a, b = run(plain, 0), run(tagged, 0)
        same = a[:2] == b[:2] and a[0] == 0
        failed += not same
        print(f"  {name:<8} {n:>4} accesses instrumented   {'same' if same else 'DIFFERENT'}   time x{b[2] / a[2]:.1f}")
        if not same:
            print(a[:2], b[:2])
    print("Faulty programs: a FAULT expected")
    _, tagged, _ = build("mistakes", [P / "mistakes.c"])
    for k, title in enumerate(["use after free", "double free", "overflow by one byte", "underflow", "free of an inner pointer",
                               "use after realloc", "pointer cut to 32 bits"], 1):
        code, text, _ = run(tagged, k)
        failed += code != 42
        print(f"  {title:<26} {text.strip() or 'nothing seen, exit ' + str(code)}")
    print("Overflow between two objects of Doom's own allocator")
    for title, defines in [("one big zone (as shipped)", []), ("one malloc per object", ["-DDIRECT"])]:
        _, tagged, _ = build("zone-direct" if defines else "zone", [P / "zone.c"] if defines else zone, defines)
        code, text, _ = run(tagged, 1)
        failed += (code == 42) != bool(defines)
        print(f"  {title:<26} {text.strip().splitlines()[-1]}")
    sys.exit(f"{failed} unexpected results" if failed else 0)

main()
