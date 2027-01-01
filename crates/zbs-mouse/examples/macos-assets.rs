//! Host-side packaging helper. No rendering dependencies in the CLI.
use anyhow::{Context, Result, bail};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};
use std::{env, fs, path::Path};

fn render(input: &str, output: &Path, width: u32) -> Result<()> {
    let tree = usvg::Tree::from_data(&fs::read(input)?, &usvg::Options::default())?;
    let scale = width as f32 / tree.size().width();
    let height = (tree.size().height() * scale).round() as u32;
    let mut pixels = Pixmap::new(width, height).context("Image dimensions")?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixels.as_mut(),
    );
    pixels.save_png(output)?;
    Ok(())
}

fn assets(dir: &Path) -> Result<()> {
    let icons = dir.join("Mouse.iconset");
    fs::create_dir_all(&icons)?;
    for (scale, suffix) in [(1, ""), (2, "@2x")] {
        for size in [16, 32, 128, 256, 512] {
            let width = size * scale;
            let source = if width == 16 {
                "Resources/Mouse-16.svg"
            } else {
                "Resources/Mouse.svg"
            };
            render(
                source,
                &icons.join(format!("icon_{size}x{size}{suffix}.png")),
                width,
            )?;
        }
        render(
            "Scripts/dmg/background.svg",
            &dir.join(format!("dmg-background{suffix}.png")),
            580 * scale,
        )?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn install(source: &str, dest: &str) -> Result<()> {
    use std::ffi::CString;
    if !Path::new(dest).try_exists()? {
        return Ok(fs::rename(source, dest)?);
    }
    let (from, to) = (CString::new(source)?, CString::new(dest)?);
    // SAFETY: the strings live throughout this call. Exchange directories
    // atomically so a failed build leaves the previous signed bundle intact.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [dir] => assets(Path::new(dir)),
        #[cfg(target_os = "macos")]
        [source, dest] => install(source, dest),
        _ => bail!("Pass an assets directory or a staged app and destination"),
    }
}
