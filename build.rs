fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rerun-if-changed=src/controllers/mac.m");
        cc::Build::new()
            .file("src/controllers/mac.m")
            .flag("-fobjc-arc")
            .compile("controllers");
        for framework in ["Foundation", "GameController"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
}
