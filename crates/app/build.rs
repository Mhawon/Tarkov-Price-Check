fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../../assets/icon.ico");
        resource.set("ProductName", "Tarkov Price Check");
        resource.set("FileDescription", "Tarkov Price Check");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=icône non intégrée : {error}");
        }
    }
}
