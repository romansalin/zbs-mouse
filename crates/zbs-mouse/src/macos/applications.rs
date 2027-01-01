//! Application metadata and icons come from Launch Services.
use super::keys::{CHROME, ITERM};
use anyhow::{Context, Result, ensure};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{
    NSImage, NSImageSymbolConfiguration, NSModalResponseOK, NSOpenPanel, NSWorkspace,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo, CGInterpolationQuality,
};
use objc2_foundation::{NSArray, NSBundle, NSFileManager, NSString, NSURL, ns_string};
use objc2_uniform_type_identifiers::UTTypeApplicationBundle;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use zbs_core::{Action, Binding, Control, Mouse};

const SAFARI: &str = "com.apple.Safari";
const PRESETS: [&str; 3] = [SAFARI, CHROME, ITERM];

fn location(id: &str) -> Option<Retained<NSURL>> {
    NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&NSString::from_str(id))
}

pub fn discover(name: &str, controls: &[Control]) -> Mouse {
    let mut mouse = Mouse::new(name);
    for app in PRESETS {
        if location(app).is_some() {
            add_profile(&mut mouse, app, controls);
        }
    }
    mouse
}

pub fn add_profile(mouse: &mut Mouse, app: &str, controls: &[Control]) {
    mouse.profiles.entry(app.to_owned()).or_insert_with(|| {
        if PRESETS.contains(&app)
            && controls.contains(&Control::TiltLeft)
            && controls.contains(&Control::TiltRight)
        {
            [
                ("tiltLeft".into(), Binding::new(Action::PreviousTab)),
                ("tiltRight".into(), Binding::new(Action::NextTab)),
            ]
            .into()
        } else {
            Default::default()
        }
    });
}

pub fn choose(main: MainThreadMarker) -> Result<Option<String>> {
    let panel = NSOpenPanel::openPanel(main);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(false);
    panel.setAllowsMultipleSelection(false);
    // SAFETY: UTTypeApplicationBundle is an immutable framework constant.
    panel.setAllowedContentTypes(&NSArray::from_slice(&[unsafe { UTTypeApplicationBundle }]));
    panel.setDirectoryURL(Some(&NSURL::fileURLWithPath(ns_string!("/Applications"))));
    if panel.runModal() != NSModalResponseOK {
        return Ok(None);
    }
    let id = panel
        .URL()
        .and_then(|url| NSBundle::bundleWithURL(&url))
        .and_then(|bundle| bundle.bundleIdentifier())
        .context("Choose another application.")?;
    ensure!(
        NSBundle::mainBundle()
            .bundleIdentifier()
            .is_none_or(|own| own != id),
        "Choose another application."
    );
    Ok(Some(id.to_string()))
}

pub fn describe(app: &str, scale: f32) -> Option<(String, Image)> {
    let path = location(app)?.path()?;
    let title = NSFileManager::defaultManager()
        .displayNameAtPath(&path)
        .to_string();
    let name = title.strip_suffix(".app").unwrap_or(&title).to_string();
    let icon = NSWorkspace::sharedWorkspace().iconForFile(&path);
    Some((name, rasterize(&icon, (21. * scale).round() as u32)?))
}

pub fn symbol(name: &str, points: u32, scale: f32) -> Image {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
        .or_else(|| {
            NSImage::imageWithSystemSymbolName_accessibilityDescription(ns_string!("square"), None)
        })
        .and_then(|image| {
            image.imageWithSymbolConfiguration(
                &NSImageSymbolConfiguration::configurationWithPointSize_weight(96.0, 0.0),
            )
        })
        .and_then(|image| rasterize(&image, (points as f32 * scale).round() as u32))
        .unwrap_or_default()
}

// Render at the display's physical size so the software renderer need not
// downsample icons. Preserve the source aspect ratio inside the square.
fn rasterize(icon: &NSImage, edge: u32) -> Option<Image> {
    let bounds = icon.size();
    let side = f64::from(edge);
    let scale = side / bounds.width.max(bounds.height).max(1.0);
    let size = CGSize::new(bounds.width * scale, bounds.height * scale);
    let origin = CGPoint::new((side - size.width) * 0.5, (side - size.height) * 0.5);
    let mut proposed = CGRect::new(CGPoint::new(0.0, 0.0), bounds);
    let mut pixels = SharedPixelBuffer::<Rgba8Pixel>::new(edge, edge);
    let space = CGColorSpace::new_device_rgb()?;
    let edge = edge as usize;
    // SAFETY: the square buffer contains four bytes per pixel. The context
    // is destroyed before the pixel buffer moves to Slint.
    unsafe {
        let image = icon.CGImageForProposedRect_context_hints(&mut proposed, None, None)?;
        let ctx = CGBitmapContextCreate(
            pixels.make_mut_bytes().as_mut_ptr().cast(),
            edge,
            edge,
            8,
            edge * 4,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )?;
        CGContext::set_interpolation_quality(Some(&ctx), CGInterpolationQuality::High);
        CGContext::draw_image(Some(&ctx), CGRect::new(origin, size), Some(&image));
    }
    Some(Image::from_rgba8_premultiplied(pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_only_fill_new_profiles_for_mice_with_both_tilts() {
        let mut mouse = Mouse::new("Example");
        add_profile(&mut mouse, SAFARI, &[Control::Middle]);
        let tilts = [Control::TiltRight, Control::TiltLeft];
        add_profile(&mut mouse, SAFARI, &tilts);
        add_profile(&mut mouse, "editor", &tilts);
        add_profile(&mut mouse, CHROME, &tilts);
        assert!(mouse.profiles[SAFARI].is_empty());
        assert!(mouse.profiles["editor"].is_empty());
        assert_eq!(mouse.profiles[CHROME]["tiltRight"].action, Action::NextTab);
    }
}
