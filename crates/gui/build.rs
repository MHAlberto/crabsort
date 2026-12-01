//! Embebe el icono del cangrejito y la metadata de versión en el ejecutable de Windows,
//! para que se vea en el Explorador, la barra de tareas, accesos directos y "Agregar o quitar programas".

fn main() {
    println!("cargo:rerun-if-changed=../../assets/crapsort.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/crapsort.ico");
    res.set("ProductName", "CrapSort");
    res.set(
        "FileDescription",
        "CrapSort - Organizador nativo de archivos",
    );
    res.set("CompanyName", "MHAlberto");
    res.set("LegalCopyright", "Copyright (c) MHAlberto - Licencia MIT");
    res.set("OriginalFilename", "crapsort.exe");
    res.set("InternalName", "crapsort");

    if let Err(err) = res.compile() {
        // No romper builds locales sin Windows SDK: el binario funciona igual, solo sin icono embebido.
        println!("cargo:warning=No se pudo embeber el icono de Windows: {err}");
    }
}
