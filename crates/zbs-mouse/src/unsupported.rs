//! Allow configuration checks on hosts without an input backend.
use super::*;

const MESSAGE: &str = "Live input requires macOS, Linux or Windows.";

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
