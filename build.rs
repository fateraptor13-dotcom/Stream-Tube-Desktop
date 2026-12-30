fn main() {
    // application icon (resource id 1 is what the window and taskbar use)
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/streamtube.rc");
        println!("cargo:rerun-if-changed=assets/streamtube.ico");
        println!("cargo:rerun-if-changed=assets/accent");
        let version = format!("VERSION={},0", env!("CARGO_PKG_VERSION").replace('.', ","));
        // taskbars show the name in here; a build without it would fall back to "streamtube"
        embed_resource::compile("assets/streamtube.rc", [version]).manifest_optional().expect("resources");
    }
}
