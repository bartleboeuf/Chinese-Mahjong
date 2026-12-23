fn main() {
    println!("cargo:rerun-if-changed=resources/chinese-mahjong.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resources = winres::WindowsResource::new();
        resources.set_icon("resources/chinese-mahjong.ico");
        resources
            .compile()
            .expect("failed to embed the Windows application icon");
    }
}
