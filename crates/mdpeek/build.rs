fn main() {
    println!("cargo:rerun-if-changed=mdpeek.rc");
    println!("cargo:rerun-if-changed=../../packaging/windows/icon.ico");
    // Fail Windows builds that cannot embed the icon instead of shipping the generic one.
    embed_resource::compile_for("mdpeek.rc", ["mdpeek"], embed_resource::NONE)
        .manifest_required()
        .expect("failed to embed the Mdpeek Windows icon");
}
