//! The desktop notification reads the same signed stable feed as macOS.
//! Only a version number crosses this boundary. No URLs from the feed are opened.
use anyhow::{Context, Result, ensure};
use base64::prelude::{BASE64_STANDARD, Engine};
use ed25519_dalek::{Signature, VerifyingKey};

pub const URL: &str = env!("ZBS_FEED_URL");

pub fn version(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.split('.');
    let mut result = [0; 3];
    for value in &mut result {
        let part = parts.next()?;
        if !part.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        *value = part.parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}

pub fn verify(data: &[u8]) -> Result<[u32; 3]> {
    let (xml, footer) = std::str::from_utf8(data)?
        .split_once("<!-- sparkle-signatures:")
        .context("Missing signature")?;
    let encoded = footer
        .lines()
        .find_map(|l| l.strip_prefix("edSignature: "))
        .context("Missing signature")?;
    let key: [u8; 32] = BASE64_STANDARD
        .decode(env!("ZBS_PUBLIC_KEY"))?
        .try_into()
        .ok()
        .context("Invalid public key")?;
    let signature = Signature::from_slice(&BASE64_STANDARD.decode(encoded)?)?;
    VerifyingKey::from_bytes(&key)?.verify_strict(xml.as_bytes(), &signature)?;
    ensure!(
        xml.contains(
            "<sparkle:bundleIdentifier>dev.romansalin.zbs-mouse</sparkle:bundleIdentifier>"
        ),
        "Unexpected bundle"
    );
    let number = xml
        .split_once("<sparkle:version>")
        .and_then(|(_, v)| v.split_once("</sparkle:version>"))
        .and_then(|(text, _)| version(text))
        .context("Expected a stable version")?;
    Ok(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_feed_matches_bundle_and_key() {
        assert_eq!(
            URL,
            "https://raw.githubusercontent.com/romansalin/zbs-mouse/main/updates/appcast.xml"
        );
        let xml = include_bytes!("../../../updates/appcast.xml");
        verify(xml).unwrap();
        let mut damaged = xml.to_vec();
        damaged[19] ^= 1;
        assert!(verify(&damaged).is_err());
    }

    #[test]
    fn versions_compare_numerically_and_reject_other_input() {
        assert!(version("1.10.0") > version("1.9.5"));
        for value in [
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.0-rc.1",
            "+1.2.3",
            "1.2.3/",
            "1.2.",
        ] {
            assert_eq!(version(value), None);
        }
    }
}
