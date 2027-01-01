fn main() {
    #[cfg(feature = "ui")]
    slint_build::compile_with_config(
        "ui/settings.slint",
        slint_build::CompilerConfiguration::new().with_style("fluent".into()),
    )
    .expect("compile ZBS Mouse settings");
}
