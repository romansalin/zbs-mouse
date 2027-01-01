//! Parse only the mouse usages in a *static* HID report descriptor.
//! No device is opened and no input reports are read.
use std::collections::HashSet;
use zbs_core::Control;

#[derive(Clone, Copy, Default)]
struct Globals {
    page: u32,
    size: u32,
    count: u32,
}

#[derive(Clone, Copy)]
struct Usage {
    page: u32,
    first: u32,
    last: u32,
}

impl Usage {
    fn includes(self, page: u32, id: u32) -> bool {
        self.page == page && (self.first..=self.last).contains(&id)
    }

    fn collect(mut self, remaining: &mut u32, controls: &mut HashSet<Control>) {
        if *remaining == 0 {
            return;
        }
        let fields = (*remaining).min(self.last - self.first + 1);
        *remaining -= fields;
        self.last = self.first + fields - 1;
        if self.page == 9 {
            for n in self.first.max(3)..=self.last.min(32) {
                controls.extend(Control::button(n as u8));
            }
        } else if self.includes(12, 0x238) {
            // Consumer AC Pan
            controls.extend([Control::TiltLeft, Control::TiltRight]);
        }
    }
}

pub fn controls(bytes: &[u8]) -> HashSet<Control> {
    parse(bytes).unwrap_or_default()
}

// Reject unbalanced collections and truncated items. Descriptor lengths, not
// device-provided field counts, bound both memory and iteration.
fn parse(mut bytes: &[u8]) -> Option<HashSet<Control>> {
    if bytes.len() > 65535 {
        return None;
    }
    let mut result = HashSet::new();
    let mut globals = Globals::default();
    let mut stack = Vec::new();
    let mut collections = Vec::new();
    let mut minimum = None;
    let mut usages = Vec::new();
    while let Some((&prefix, rest)) = bytes.split_first() {
        if prefix == 0xfe {
            return None;
        }
        let len = [0, 1, 2, 4][usize::from(prefix & 3)];
        let (data, rest) = rest.split_at_checked(len)?;
        bytes = rest;
        let mut raw = [0; 4];
        raw[..len].copy_from_slice(data);
        let value = u32::from_le_bytes(raw);
        let page = if len == 4 { value >> 16 } else { globals.page };
        let id = value & 0xffff;
        match prefix & 0xfc {
            0x04 => globals.page = value,
            0x74 => globals.size = value,
            0x94 => globals.count = value,
            0xa4 => stack.push(globals),
            0xb4 => globals = stack.pop()?,
            0x08 => usages.push(Usage {
                page,
                first: id,
                last: id,
            }),
            0x18 => minimum = Some((page, id)),
            0x28 => {
                if let Some((start_page, first)) = minimum.take()
                    && start_page == page
                    && first <= id
                {
                    usages.push(Usage {
                        page,
                        first,
                        last: id,
                    });
                }
            }
            0xa0 => {
                let mouse = if value == 1 {
                    usages.iter().any(|u| u.includes(1, 2))
                } else {
                    collections.last().copied().unwrap_or(false)
                };
                collections.push(mouse);
            }
            0xc0 => {
                collections.pop()?;
            }
            0x80 if collections.last() == Some(&true) && value & 3 == 2 && globals.size > 0 => {
                let mut remaining = globals.count;
                for usage in &usages {
                    usage.collect(&mut remaining, &mut result);
                }
            }
            _ => {}
        }
        if prefix & 0x0c == 0 {
            minimum = None;
            usages.clear();
        }
    }
    (collections.is_empty() && stack.is_empty()).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor(count: u8) -> Vec<u8> {
        vec![
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x19, 1, 0x29, count, 0x95, count, 0x75, 1, 0x81, 2, 0xc0,
        ]
    }

    #[test]
    fn mouse_collections_and_horizontal_pan_only() {
        for count in [2, 3, 4, 5, 6, 8, 12, 32, 255] {
            assert_eq!(
                controls(&descriptor(count)),
                (3..=count).filter_map(Control::button).collect()
            );
        }
        let mut data = descriptor(3);
        data.pop();
        data.extend([
            5, 1, 9, 0x38, 0x75, 8, 0x95, 1, 0x81, 6, 5, 12, 0x0a, 0x38, 2, 0x81, 6, 0xc0,
        ]);
        assert_eq!(
            controls(&data),
            [Control::Middle, Control::TiltLeft, Control::TiltRight].into()
        );
        for end in 0..data.len() {
            assert!(controls(&data[..end]).is_empty());
        }
        data[3] = 6;
        assert!(controls(&data).is_empty());
        assert!(controls(&[0xfe, 0xff]).is_empty());
    }

    #[test]
    fn respects_counts_sparse_usages_push_pop_and_padding() {
        let sparse = [
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x75, 1, 9, 6, 0x19, 8, 0x29, 9, 0x19, 12, 0x29, 20, 0x95,
            4, 0x81, 2, 9, 22, 0x95, 1, 0x81, 3, 0xc0,
        ];
        assert_eq!(controls(&sparse), [6, 8, 9, 12].map(Control::Extra).into());
        let stacked = [
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x95, 1, 9, 3, 0x81, 2, 0x75, 1, 0xa4, 0x75, 0, 0x95, 32,
            0x19, 1, 0x29, 32, 0x81, 2, 0xb4, 9, 6, 0x81, 2, 0xc0,
        ];
        assert_eq!(controls(&stacked), [Control::Extra(6)].into());
        let huge = [
            5, 1, 9, 2, 0xa1, 1, 5, 9, 0x75, 1, 0x19, 1, 0x2a, 0xff, 0xff, 0x97, 0xff, 0xff, 0xff,
            0xff, 0x81, 2, 0xc0,
        ];
        assert_eq!(controls(&huge).len(), 30);
    }
}
