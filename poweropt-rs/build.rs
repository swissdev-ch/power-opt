fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/poweropt.ico");
        res.set_manifest_file("app.manifest");
        res.set("ProductName", "PowerOpt");
        res.set("FileDescription", "PowerOpt — Windows 11 Power & Display Utility");
        res.set("LegalCopyright", "Copyright (c) 2026 SwissDev — Source-Available Personal License");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Windows resource compiler unavailable locally ({e}); icon/manifest will be embedded on MSVC/CI builds.");
        }
    }
}
