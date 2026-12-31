# Reproduce the Windows idle experiment

[Interpretation](../language.md) · [Original measured series](results.json)

These are complete, disposable research programs. Run only in an empty scratch directory on Windows x64. Each worker speaks a private one-byte protocol over pipes to the local measurement parent. Nothing connects to a Wi-Fi network, opens a service, changes startup or contacts a host. The loader is pointed at System32 for the six shared dependencies.

1. Save the six blocks under their exact headings. Use a fresh PowerShell 7 session with the x64 Visual C++ tools, the Visual Studio developer shell, Roslyn, x64 .NET 10 runtime, MSVC Rust toolchain, Go, Python 3 and psutil already installed. The measured versions are in [the record](results.json).
2. Review and run `.\build.ps1` from that folder. It sets the compiler environment in this session. It writes workers, runtime configuration and build artifacts beside the sources. Both MSVC builds use the same file. The C++ branch adds scoped module cleanup.
3. Run `python .\measure.py` there. Allow about five minutes on an awake machine. The harness overwrites `results.json` in that folder after every measured round. A finished series includes `end_utc`, `medians` and `long_check`. Compare the observations field with the nested `run` object in the published record. Keep changes of platform or toolchain visible.
4. The expected startup byte is 253. Load is 254. Exit is 255. For each 7-bit mask reply with the 1-based index of its lowest set bit, or 0 if empty. The parent calculates this by bit arithmetic. Each worker scans the bits in priority order. A missing or unexpected response, worker failure or timeout invalidates the run.

This is deliberately a tiny workload. DLL loading does not initialize WLAN, WinHTTP or COM. The parent starts children in a seeded order and measures user plus kernel CPU time. Host load, caching, antivirus, measurement order, page sharing and accounting granularity can all move the observations. Never compare the managed DLL file size to a self-contained distribution.

## worker.c

```c
#define WIN32_LEAN_AND_MEAN
#include <windows.h>

static const wchar_t *const names[] = {
    L"wlanapi.dll", L"winhttp.dll", L"iphlpapi.dll",
    L"ole32.dll", L"user32.dll", L"shell32.dll"
};

#ifdef __cplusplus
struct Modules {
    HMODULE list[6]{};
    ~Modules() {
        for (int i = 5; i >= 0; --i)
            if (list[i]) FreeLibrary(list[i]);
    }
};
#endif

int main(void) {
#ifdef __cplusplus
    Modules modules;
    HMODULE *libs = modules.list;
#else
    HMODULE libs[6] = {0};
#endif
    HANDLE in = GetStdHandle(STD_INPUT_HANDLE);
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    BYTE reply = 253, data = 0;
    DWORD n = 0;
    for (;;) {
        if (!WriteFile(out, &reply, 1, &n, NULL) || n != 1) return 2;
        if (!ReadFile(in, &data, 1, &n, NULL) || n != 1) return 3;
        if (data == 255) break;
        if (data == 254) {
            for (int i = 0; i < 6; ++i) {
                libs[i] = LoadLibraryExW(names[i], NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
                if (!libs[i]) return 4;
            }
            reply = 254;
        } else {
            reply = 0;
            for (BYTE i = 0; i < 7; ++i) {
                if (data & (1u << i)) { reply = i + 1; break; }
            }
        }
    }
#ifndef __cplusplus
    for (int i = 5; i >= 0; --i) if (libs[i]) FreeLibrary(libs[i]);
#endif
    return 0;
}
```

## worker.rs

```rust
use std::ffi::c_void;
use std::io::{Read, Write};

#[link(name="kernel32")]
unsafe extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);
impl Drop for Module {
    fn drop(&mut self) {
        // Only successfully loaded modules enter this type.
        unsafe { FreeLibrary(self.0); }
    }
}
fn main() {
    let mut libs = Vec::new();
    let (mut input, mut out) = (std::io::stdin().lock(), std::io::stdout().lock());
    let mut code = [253u8];
    loop {
        out.write_all(&code).unwrap();
        out.flush().unwrap();
        input.read_exact(&mut code).unwrap();
        match code[0] {
            255 => break,
            254 => {
                for name in ["wlanapi.dll", "winhttp.dll", "iphlpapi.dll",
                             "ole32.dll", "user32.dll", "shell32.dll"] {
                    let w: Vec<u16> = name.encode_utf16().chain([0]).collect();
                    // The name is NUL-terminated and lives across the call. Search System32.
                    let h = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), 0x800) };
                    assert!(!h.is_null());
                    libs.push(Module(h));
                }
            }
            val => {
                code[0] = 0;
                for i in 0..7 {
                    if val & (1 << i) != 0 { code[0] = i + 1; break; }
                }
            }
        }
    }
}
```

## worker.go

```go
package main

import (
    "io"
    "os"
    "runtime"
    "syscall"
    "unsafe"
)

func main() {
    b := []byte{253}
    for {
        if _, err := os.Stdout.Write(b); err != nil { panic(err) }
        if _, err := io.ReadFull(os.Stdin,b); err != nil { panic(err) }
        switch b[0] {
        case 255: return
        case 254:
            load := syscall.NewLazyDLL("kernel32.dll").NewProc("LoadLibraryExW")
            for _, name := range []string{"wlanapi.dll", "winhttp.dll", "iphlpapi.dll",
                "ole32.dll", "user32.dll", "shell32.dll"} {
                p, err := syscall.UTF16PtrFromString(name)
                if err != nil { panic(err) }
                h, _, e := load.Call(uintptr(unsafe.Pointer(p)), 0, 0x800)
                runtime.KeepAlive(p)
                if h == 0 { panic(e) }
                defer syscall.FreeLibrary(syscall.Handle(h))
            }
        default:
            v := b[0]
            b[0] = 0
            for i:=byte(0); i<7; i++ {
                if v & (1 << i) != 0 { b[0] = i+1; break }
            }
        }
    }
}
```

## worker.cs

```csharp
using System;
using System.Runtime.InteropServices;
static class Worker {
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, ExactSpelling=true)]
    static extern IntPtr LoadLibraryExW(string name, IntPtr file, uint flags);
    [DllImport("kernel32.dll")]
    static extern bool FreeLibrary(IntPtr module);
    [DllImport("kernel32.dll")]
    static extern IntPtr GetStdHandle(int kind);
    [DllImport("kernel32.dll")]
    static extern bool ReadFile(IntPtr h, out byte b, uint n, out uint count, IntPtr asyncInfo);
    [DllImport("kernel32.dll")]
    static extern bool WriteFile(IntPtr h, ref byte b, uint n, out uint count, IntPtr asyncInfo);
    static int Main() {
        var libs = new IntPtr[6];
        var input = GetStdHandle(-10);
        var output = GetStdHandle(-11);
        byte reply = 253, data;
        uint n;
        try {
            for (;;) {
                if (!WriteFile(output, ref reply, 1, out n, IntPtr.Zero) || n != 1) return 2;
                if (!ReadFile(input, out data, 1, out n, IntPtr.Zero) || n != 1) return 3;
                if (data == 255) return 0;
                if (data == 254) {
                    int i = 0;
                    foreach (string name in new[] {"wlanapi.dll", "winhttp.dll", "iphlpapi.dll",
                        "ole32.dll", "user32.dll", "shell32.dll"}) {
                        var h = LoadLibraryExW(name, IntPtr.Zero, 0x800);
                        if (h == IntPtr.Zero) return 4;
                        libs[i++] = h;
                    }
                    reply = 254;
                } else {
                    reply = 0;
                    for (byte i = 0; i < 7; ++i) {
                        if ((data & (1 << i)) != 0) { reply = (byte)(i + 1); break; }
                    }
                }
            }
        }
        finally {
            for (int i = 5; i >= 0; --i)
                if (libs[i] != IntPtr.Zero) FreeLibrary(libs[i]);
        }
    }
}
```

## build.ps1

```powershell
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vs) { throw 'Install the x64 Visual C++ tools first' }
Import-Module "$vs\Common7\Tools\Microsoft.VisualStudio.DevShell.dll"
Enter-VsDevShell -VsInstallPath $vs -DevCmdArguments '-arch=x64 -host_arch=x64' -SkipAutomaticLocation
Set-Location -LiteralPath $PSScriptRoot
cl.exe /TC /std:c17 /O2 /MT /W4 /WX /Fec.exe worker.c /link /OPT:REF /OPT:ICF /INCREMENTAL:NO
if ($LASTEXITCODE) { throw 'C build failed' }
cl.exe /nologo /TP /std:c++20 /EHsc /O2 /MT /W4 /WX /Fecpp.exe worker.c /link /OPT:REF /OPT:ICF /INCREMENTAL:NO
if ($LASTEXITCODE) { throw 'C++ build failed' }
rustc -V
rustc --edition=2024 -C opt-level=3 -C panic=abort -C lto=yes -C strip=symbols -C target-feature=+crt-static worker.rs -o rust.exe
if ($LASTEXITCODE) { throw 'Rust build failed' }
$env:GOTOOLCHAIN='local'
$env:GOPROXY='off'
$env:CGO_ENABLED='0'
go version
go build -trimpath -ldflags '-s -w' -o goworker.exe worker.go
if ($LASTEXITCODE) { throw 'Go build failed' }
$runtime = Get-ChildItem -Directory "$env:ProgramFiles\dotnet\shared\Microsoft.NETCore.App\10.0.*" | Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
if (-not $runtime) { throw '.NET 10 x64 runtime is required' }
Write-Output $runtime.Name
& "$vs\MSBuild\Current\Bin\Roslyn\csc.exe" /version
& "$vs\MSBuild\Current\Bin\Roslyn\csc.exe" /nologo /noconfig /nostdlib+ /optimize+ /platform:x64 /debug- /target:exe /out:managed.dll "/reference:$($runtime.FullName)\System.Private.CoreLib.dll" worker.cs
if ($LASTEXITCODE) { throw 'C# build failed' }
'{"runtimeOptions":{"tfm":"net10.0","framework":{"name":"Microsoft.NETCore.App","version":"10.0.0"}}}' | Set-Content -LiteralPath managed.runtimeconfig.json -Encoding Ascii
Get-Item -LiteralPath c.exe,cpp.exe,rust.exe,goworker.exe,managed.dll | Select-Object Name,Length
```

## measure.py

```python
import ctypes as ct
from ctypes import wintypes as wt
from datetime import datetime, timezone
import json, os, platform, random, statistics, subprocess, threading, time
from pathlib import Path
import psutil

os.chdir(Path(__file__).resolve().parent)
K = ct.WinDLL("kernel32", use_last_error=True)
K.OpenProcess.argtypes = [wt.DWORD, wt.BOOL, wt.DWORD]
K.OpenProcess.restype = wt.HANDLE
K.QueryProcessCycleTime.argtypes = [wt.HANDLE, ct.POINTER(ct.c_ulonglong)]
K.QueryProcessCycleTime.restype = wt.BOOL
K.CloseHandle.argtypes = [wt.HANDLE]
K.CloseHandle.restype = wt.BOOL
names = {"C": ["c.exe"], "C++": ["cpp.exe"], "Rust": ["rust.exe"],
         "Go": ["goworker.exe"], "C#": ["dotnet.exe", "managed.dll"]}
N, IDLE, LONG, SEED = 11, 12, 135, 104729
rng = random.Random(SEED)
events = bytes(range(128)) * 32
answer = bytes((mask & -mask).bit_length() for mask in events)

def sample(p):
    proc = psutil.Process(p.pid)
    m = proc.memory_info()
    c = proc.cpu_times()
    h = K.OpenProcess(0x1000, False, p.pid)
    if not h:
        raise ct.WinError(ct.get_last_error())
    try:
        ticks = ct.c_ulonglong()
        if not K.QueryProcessCycleTime(h, ct.byref(ticks)):
            raise ct.WinError(ct.get_last_error())
    finally:
        K.CloseHandle(h)
    return dict(private=m.private, working=m.rss, handles=proc.num_handles(),
                threads=proc.num_threads(), cpu_ms=(c.system+c.user)*1000, cycles=ticks.value)

def read(p, expected):
    got = p.stdout.read(1)
    if got != bytes([expected]):
        raise RuntimeError((p.args, got, expected, p.poll()))

def measure(delay):
    entries, procs, timers, start = {}, {}, [], {}
    try:
        for name in rng.sample(list(names), k=len(names)):
            t = time.perf_counter()
            p = subprocess.Popen(names[name], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                 bufsize=0, creationflags=subprocess.CREATE_NO_WINDOW)
            procs[name] = p
            timer = threading.Timer(delay+60, p.kill)
            timers.append(timer)
            timer.start()
            read(p,253)
            elapsed = time.perf_counter()-t
            bare = sample(p)
            p.stdin.write(b"\xfe")
            read(p,254)
            loaded = sample(p)
            t = time.perf_counter()
            for value, expected in zip(events,answer,strict=True):
                p.stdin.write(bytes([value]))
                read(p,expected)
            batch = time.perf_counter()-t
            after = sample(p)
            entries[name] = dict(ready_ms=round(elapsed*1000,3), bare_bytes=bare["private"],
                loaded_bytes=loaded["private"], batch_ms=round(batch*1000,3),
                batch_cpu_ms=round(after["cpu_ms"]-loaded["cpu_ms"],5))
        time.sleep(0.25)
        for name,p in procs.items():
            start[name] = (sample(p),time.perf_counter())
        time.sleep(delay)
        for name,p in procs.items():
            end = sample(p)
            before,t = start[name]
            entries[name].update(idle_s=round(time.perf_counter()-t,4),
                private_bytes=end["private"], working_bytes=end["working"],
                handles=end["handles"], threads=end["threads"],
                idle_cpu_ms=round(end["cpu_ms"]-before["cpu_ms"],5),
                idle_cycles=end["cycles"]-before["cycles"])
        for p in procs.values():
            p.stdin.write(b"\xff")
            if p.wait(timeout=5) != 0:
                raise RuntimeError((p.args,p.returncode))
        return entries
    finally:
        for timer in timers:
            timer.cancel()
        for p in procs.values():
            if p.poll() is None:
                p.kill()
                p.wait()
            p.stdin.close()
            p.stdout.close()

def now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")

def write(data):
    Path("results.tmp").write_text(json.dumps(data, indent=2)+"\n",encoding="utf-8")
    Path("results.tmp").replace("results.json")

if __name__ == "__main__":
    data = dict(start_utc=now(), os=platform.platform(), python=platform.python_version(),
        psutil=psutil.__version__, threads_available=os.cpu_count(), seed=SEED, rounds=N,
        warmup_rounds_excluded=1, mask_responses_per_worker_per_round=len(answer),
        nominal_idle_s=IDLE, long_idle_s=LONG,
        file_bytes={name:Path(cmd[-1]).stat().st_size for name,cmd in names.items()},
        observations=[])
    measure(0.25)
    print("All workers passed warmup",flush=True)
    for i in range(N):
        data["observations"].append(measure(IDLE))
        write(data)
        print("Finished measured round",i+1,flush=True)
    data["long_check"]=measure(LONG)
    data["medians"]={name:{k:statistics.median(r[name][k] for r in data["observations"])
                    for k in data["observations"][0][name]} for name in names}
    data["end_utc"]=now()
    write(data)
    print(json.dumps(data["medians"],indent=2))
```
