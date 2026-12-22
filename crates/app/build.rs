fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    icon_pack();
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

/// Pack d'icônes d'objets (`TPC_ICON_PACK`, construit par l'exemple `icon_pack` de tpc-core).
/// Sans lui, l'appli télécharge les icônes à la demande.
fn icon_pack() {
    println!("cargo:rerun-if-env-changed=TPC_ICON_PACK");
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icons.pack");
    let bytes = match std::env::var("TPC_ICON_PACK") {
        Ok(path) => {
            println!("cargo:rerun-if-changed={path}");
            std::fs::read(&path).unwrap_or_else(|e| panic!("TPC_ICON_PACK {path} : {e}"))
        }
        Err(_) => Vec::new(),
    };
    std::fs::write(out, bytes).unwrap();
}
