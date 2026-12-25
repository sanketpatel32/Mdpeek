fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // GPUI's nested view construction can exceed the default 1 MiB debug stack.
        // Reserve address space while keeping the initial commit at one page.
        println!("cargo:rustc-link-arg-bin=mdpeek=/STACK:4194304,4096");
    }
    println!("cargo:rerun-if-changed=mdpeek.rc");
    println!("cargo:rerun-if-changed=../../packaging/windows/icon.ico");
    println!("cargo:rerun-if-changed=../../TERMINAL-NOTICES.txt");
    // Fail Windows builds that cannot embed the icon instead of shipping the generic one.
    embed_resource::compile_for("mdpeek.rc", ["mdpeek"], embed_resource::NONE)
        .manifest_required()
        .expect("failed to embed the Mdpeek Windows icon");
}
