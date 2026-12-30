fn main() {
    // DLL liées à l'exe : cherchées dans System32 seulement (0x800 =
    // LOAD_LIBRARY_SEARCH_SYSTEM32), jamais dans le dossier de l'exe. La CI
    // relit la valeur dans l'exe produit (`scripts/exe/controler.py`).
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
    // Manifeste Windows explicite : `asInvoker` (jamais d'invite UAC au
    // lancement, VIG-2) et contrôles communs v6 requis par les boîtes de
    // dialogue natives.
    let attributs =
        tauri_build::WindowsAttributes::new().app_manifest(include_str!("diwall.exe.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(attributs))
        .unwrap_or_else(|e| panic!("échec de tauri-build : {e:#}"));
}
