//! The existing Swift application handles macOS. Allow configuration tests on other hosts.
use super::*;

const MESSAGE: &str = "Live input requires Linux or Windows. On macOS use the native Swift app.";

pub fn devices() -> Result<Vec<DeviceInfo>> {
    bail!(MESSAGE)
}
pub fn probe(_: DeviceInfo, _: Arc<AtomicBool>) -> Result<()> {
    bail!(MESSAGE)
}
pub fn run(session: Session, _: impl FnOnce()) -> Result<()> {
    let _ = (session.device, session.mouse, session.profile, session.stop);
    bail!(MESSAGE)
}
