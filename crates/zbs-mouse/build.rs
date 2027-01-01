fn main() {
    let path = "../../Resources/Info.plist";
    println!("cargo:rerun-if-changed={path}");
    println!("cargo:rerun-if-env-changed=RELEASE_TAG");
    let info = std::fs::read_to_string(path).expect("missing Info.plist");
    for (name, key) in [
        ("ZBS_PUBLIC_KEY", "SUPublicEDKey"),
        ("ZBS_FEED_URL", "SUFeedURL"),
    ] {
        let prefix = format!("<key>{key}</key>");
        let value = info
            .split_once(&prefix)
            .and_then(|(_, s)| s.trim_start().strip_prefix("<string>"))
            .and_then(|s| s.split_once("</string>"))
            .map(|(value, _)| value)
            .expect("invalid update policy");
        println!("cargo:rustc-env={name}={value}");
    }
    println!(
        "cargo:rustc-env=ZBS_RELEASE_TAG={}",
        std::env::var("RELEASE_TAG").unwrap_or_default()
    );
    #[cfg(feature = "ui")]
    slint_build::compile_with_config(
        "ui/settings.slint",
        slint_build::CompilerConfiguration::new().with_style(
            if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
                "cupertino"
            } else {
                "fluent"
            }
            .into(),
        ),
    )
    .expect("compile ZBS Mouse settings");
}
