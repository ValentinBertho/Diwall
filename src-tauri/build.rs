fn main() {
    // Manifeste Windows explicite : `asInvoker` (jamais d'invite UAC au
    // lancement, VIG-2) et contrôles communs v6 requis par les boîtes de
    // dialogue natives.
    let attributs =
        tauri_build::WindowsAttributes::new().app_manifest(include_str!("diwall.exe.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(attributs))
        .unwrap_or_else(|e| panic!("échec de tauri-build : {e:#}"));
}
