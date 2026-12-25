fn main() {
    // Lo script di build gira sull'host: il target si legge da CARGO_CFG_*.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/calibro.ico");
        res.set("ProductName", "Calibro");
        res.set("FileDescription", "Calibro - Xbox 360 stick calibration / calibrazione stick Xbox 360");
        res.set("CompanyName", "Calibro");
        res.set("LegalCopyright", "MIT");
        res.set("FileVersion", "1.1.0.0");
        res.set("ProductVersion", "1.1.0.0");
        if let Err(e) = res.compile() {
            panic!("winresource: {e}");
        }
    }
    println!("cargo:rerun-if-changed=assets/calibro.ico");
    println!("cargo:rerun-if-changed=build.rs");
}
