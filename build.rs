fn main() {
    println!("cargo:rerun-if-changed=assets");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/app.ico");
    res.set_manifest_file("assets/app.manifest");
    res.set("ProductName", "MarClean");
    res.set("FileDescription", "MarClean");
    res.compile().expect("gagal menyisipkan ikon dan manifest");
}
