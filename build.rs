fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Hybrid-graphics machines pick the GPU for a process by looking for
        // these two exports in the exe (NVIDIA Optimus and AMD PowerXpress).
        // Without them the window can land on the integrated part, and on one
        // machine that meant the GUI died inside AMD's OpenGL driver before
        // main() ran -- no window, no log, nothing to report (#32, #23).
        // MSVC takes /EXPORT; the GNU linker used for a Linux cross-build does not.
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
            // GNU ld has no /EXPORT. A .def file names just these two symbols.
            let def = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap())
                .join("gpu-exports.def");
            std::fs::write(
                &def,
                "EXPORTS\nNvOptimusEnablement DATA\nAmdPowerXpressRequestHighPerformance DATA\n",
            )
            .expect("write gpu export def");
            println!("cargo:rustc-link-arg-bins={}", def.display());
        } else {
            println!("cargo:rustc-link-arg-bins=/EXPORT:NvOptimusEnablement,DATA");
            println!("cargo:rustc-link-arg-bins=/EXPORT:AmdPowerXpressRequestHighPerformance,DATA");
        }
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "DLSS5oneclick");
        res.set(
            "FileDescription",
            "One-click ReShade + RenoDX DLSS 5 setup",
        );
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource failed: {e}");
        }
    }
}
