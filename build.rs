fn main() {
    println!("cargo:rerun-if-changed=android/AndroidManifest.xml");
    let manifest = std::fs::read_to_string("android/AndroidManifest.xml").unwrap_or_default();
    let version = manifest
        .split("android:versionName=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .filter(|v| !v.is_empty())
        .unwrap_or(env!("CARGO_PKG_VERSION"));
    println!("cargo:rustc-env=ATLAS_VERSION={version}");
}
