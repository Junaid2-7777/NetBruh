use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    assert_eq!(
        env::var("TARGET").unwrap(),
        "x86_64-pc-windows-msvc",
        "NetBruh targets Windows x64 MSVC."
    );
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-env-changed=RC");
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join("Windows Kits/10/bin");
    let rc = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| {
            fs::read_dir(sdk)
                .ok()?
                .flatten()
                .map(|entry| entry.path().join("x64/rc.exe"))
                .filter(|p| p.is_file())
                .max()
        })
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // The optional HTTPS checks are off by default. Link only their
    // proxy, DNS and TLS entry points on first use. Keep Winsock eager so
    // resolving WSAGetLastError cannot disturb the error being inspected.
    println!("cargo:rustc-link-arg-bin=NetBruh=delayimp.lib");
    println!("cargo:rustc-link-arg-bin=NetBruh=/DELAY:NOBIND");
    for library in ["winhttp.dll", "dnsapi.dll", "secur32.dll"] {
        println!("cargo:rustc-link-arg-bin=NetBruh=/DELAYLOAD:{library}");
    }
    for bin in ["NetBruh", "NetBruh-Preview"] {
        let resource = out.join(format!("{bin}.res"));
        let mut compile = Command::new(&rc);
        compile.arg("/nologo");
        if bin.ends_with("-Preview") {
            compile.args(["/d", "OFFLINE_PREVIEW"]);
        }
        let status = compile
            .arg("/fo")
            .arg(&resource)
            .arg("assets/app.rc")
            .status()
            .expect("Install the Windows SDK or set RC to the path of rc.exe.");
        assert!(status.success());
        println!("cargo:rustc-link-arg-bin={bin}={}", resource.display());
    }
}
