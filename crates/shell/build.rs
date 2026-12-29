//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/velour.ico")
        .set_manifest_file("res/velour.manifest")
        .set("ProductName", "Velour")
        .set("FileDescription", "Velour")
        .set("CompanyName", "Velour contributors")
        .set("OriginalFilename", "velour.exe")
        .set("InternalName", "velour")
        .set("LegalCopyright", "Smooth contributors and Velour contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
