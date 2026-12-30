//! Lie l'icône FANAL comme ressource Windows dans Fanal.exe (lot P3.1-H2).
//!
//! Le binaire client vit dans `fanal-client` ; il porte la même icône que
//! `outils/paquets/icone.ico` et la ressource partagée `icone_ressource.rs`.
include!("../../outils/paquets/icone_ressource.rs");

fn main() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let ico = racine.join("../../outils/paquets/icone.ico");
    let partage = racine.join("../../outils/paquets/icone_ressource.rs");
    println!("cargo:rerun-if-changed={}", ico.display());
    println!("cargo:rerun-if-changed={}", partage.display());
    let octets =
        std::fs::read(&ico).unwrap_or_else(|e| panic!("lecture de {} : {e}", ico.display()));
    let res = ressource_icone(&octets)
        .unwrap_or_else(|e| panic!("icône FANAL invalide ({} ) : {e}", ico.display()));
    let sortie = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"))
        .join("fanal-client-icone.res");
    std::fs::write(&sortie, res)
        .unwrap_or_else(|e| panic!("écriture de {} : {e}", sortie.display()));
    // link.exe et lld-link prennent un .res comme entrée ; GNU ld non (cible MSVC seulement).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg-bins={}", sortie.display());
    }
}
