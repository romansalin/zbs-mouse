//! Device metadata from IORegistry. Do not open a HID input stream.
use super::{DeviceInfo, hid};
use anyhow::{Context, Result, ensure};
use objc2_core_foundation::{CFData, CFNumber, CFRetained, CFString, CFType};
use objc2_io_kit::{
    IOIteratorNext, IOObjectRelease, IORegistryEntryCreateCFProperty,
    IORegistryEntryCreateIterator, IORegistryEntryGetRegistryEntryID, IOServiceGetMatchingServices,
    IOServiceMatching, kIOMainPortDefault, kIORegistryIterateRecursively, kIOServicePlane,
};
use std::collections::{BTreeMap, HashMap};
use zbs_core::Control;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Hardware {
    pub devices: BTreeMap<String, DeviceInfo>,
    pub senders: HashMap<u64, String>,
}

struct Entry(u32);
impl Drop for Entry {
    fn drop(&mut self) {
        IOObjectRelease(self.0);
    }
}

impl Entry {
    fn entries(&self) -> impl Iterator<Item = Entry> {
        std::iter::from_fn(|| match IOIteratorNext(self.0) {
            0 => None,
            entry => Some(Entry(entry)),
        })
    }

    fn property(&self, key: &str) -> Option<CFRetained<CFType>> {
        let key = CFString::from_str(key);
        // SAFETY: self owns a live entry. The key is valid throughout this call.
        unsafe { IORegistryEntryCreateCFProperty(self.0, Some(&key), None, 0) }
    }

    fn number(&self, key: &str) -> Option<u16> {
        let n = self.property(key)?.downcast::<CFNumber>().ok()?.as_i64()?;
        u16::try_from(n).ok().filter(|n| *n != 0)
    }

    fn sender(&self) -> Option<u64> {
        let mut id = 0;
        // SAFETY: id is writable and the service is owned by this Entry.
        let status = unsafe { IORegistryEntryGetRegistryEntryID(self.0, &mut id) };
        (status == 0 && id != 0).then_some(id)
    }

    fn descendants(&self) -> Option<Entry> {
        let mut children = 0;
        // SAFETY: IOKit takes a const NUL-terminated plane name. The generated
        // binding models the C array parameter as a mutable pointer.
        let status = unsafe {
            IORegistryEntryCreateIterator(
                self.0,
                kIOServicePlane.as_ptr().cast_mut().cast(),
                kIORegistryIterateRecursively,
                &mut children,
            )
        };
        (status == 0 && children != 0).then(|| Entry(children))
    }
}

pub fn scan() -> Result<Hardware> {
    let mut iterator = 0;
    // SAFETY: IOServiceGetMatchingServices consumes a retained dictionary
    // and initializes iterator on success. IOServiceMatching takes a C string.
    let status = unsafe {
        let matches = IOServiceMatching(c"IOHIDDevice".as_ptr()).context("No HID registry")?;
        IOServiceGetMatchingServices(kIOMainPortDefault, Some((&*matches).into()), &mut iterator)
    };
    ensure!(status == 0, "Cannot list mice in IORegistry ({status})");
    let mut result = Hardware::default();
    if iterator == 0 {
        return Ok(result);
    }
    for service in Entry(iterator).entries() {
        if service.number("PrimaryUsagePage") != Some(1)
            || service.number("PrimaryUsage") != Some(2)
        {
            continue;
        }
        let (Some(vendor), Some(product)) =
            (service.number("VendorID"), service.number("ProductID"))
        else {
            continue;
        };
        let id = format!("{vendor:04x}:{product:04x}");
        let name = service
            .property("Product")
            .and_then(|v| v.downcast::<CFString>().ok())
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| id.clone());
        if name.to_lowercase().contains("trackpad") {
            continue;
        }
        let device = result
            .devices
            .entry(id.clone())
            .or_insert_with(|| DeviceInfo {
                name,
                path: id.clone(),
                id: id.clone(),
                controls: vec![],
            });
        if let Some(bytes) = service
            .property("ReportDescriptor")
            .and_then(|v| v.downcast::<CFData>().ok())
            .filter(|d| d.len() <= 65535)
        {
            let mut controls = hid::controls(&bytes.to_vec());
            controls.extend(&device.controls);
            device.controls = Control::all().filter(|c| controls.contains(c)).collect();
        }
        // Quartz identifies either the device or an event service under it.
        if let Some(sender) = service.sender() {
            result.senders.insert(sender, id.clone());
        }
        if let Some(children) = service.descendants() {
            for child in children.entries() {
                if let Some(sender) = child.sender() {
                    result.senders.insert(sender, id.clone());
                }
            }
        }
    }
    Ok(result)
}
