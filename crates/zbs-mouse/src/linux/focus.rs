use anyhow::{Context, Result, bail};
use std::{sync::mpsc, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::xproto::{Atom, AtomEnum, ConnectionExt, KeyButMask, Window},
};
use zbs_core::{COMMON, Modifier};

type Reply = mpsc::SyncSender<Option<Snapshot>>;

/// Query only at remappable presses. Keep X11 round trips off the thread
/// forwarding the pointer. Wayland sessions never consult Xwayland.
pub struct Focus {
    fixed: Option<String>,
    x11: Option<mpsc::SyncSender<Reply>>,
}

pub struct Snapshot {
    pub app: String,
    pub layer: Option<Modifier>,
}

impl Focus {
    pub fn new(fixed: Option<String>) -> Result<Self> {
        let x11 = if crate::automatic_focus() {
            let (tx, rx) = mpsc::sync_channel(1);
            let (ready, started) = mpsc::sync_channel(1);
            let auto = fixed.is_none();
            std::thread::spawn(move || {
                if let Err(e) = serve(rx, &ready, auto) {
                    let _ = ready.send(Err(e));
                }
            });
            started
                .recv_timeout(Duration::from_secs(2))
                .context("X11 startup timed out")?
                .context("Cannot query the X11 display")?;
            Some(tx)
        } else {
            None
        };
        Ok(Self { fixed, x11 })
    }

    pub fn current(&self) -> Result<Option<Snapshot>> {
        let mut focus = if let Some(ref x11) = self.x11 {
            let (tx, rx) = mpsc::sync_channel(1);
            match x11.try_send(tx) {
                Ok(()) => {}
                Err(mpsc::TrySendError::Full(_)) => return Ok(None),
                Err(mpsc::TrySendError::Disconnected(_)) => bail!("X11 connection closed"),
            }
            match rx.recv_timeout(Duration::from_millis(20)) {
                Ok(Some(s)) => s,
                Ok(None) | Err(mpsc::RecvTimeoutError::Timeout) => return Ok(None),
                Err(mpsc::RecvTimeoutError::Disconnected) => bail!("X11 connection closed"),
            }
        } else {
            Snapshot {
                app: COMMON.into(),
                layer: None,
            }
        };
        if let Some(p) = &self.fixed {
            focus.app.clone_from(p);
        }
        Ok(Some(focus))
    }
}

fn serve(
    requests: mpsc::Receiver<Reply>,
    ready: &mpsc::SyncSender<Result<()>>,
    auto: bool,
) -> Result<()> {
    let (conn, screen) = x11rb::connect(None)?;
    let root = conn.setup().roots[screen].root;
    let active = if auto {
        Some(
            conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")?
                .reply()?
                .atom,
        )
    } else {
        None
    };
    conn.query_pointer(root)?.reply()?;
    let _ = ready.send(Ok(()));
    for reply in requests {
        let _ = reply.send(snapshot(&conn, root, active)?);
    }
    Ok(())
}

fn snapshot(
    conn: &impl Connection,
    root: Window,
    active: Option<Atom>,
) -> Result<Option<Snapshot>> {
    let mask = conn.query_pointer(root)?.reply()?.mask;
    let mut mods = [
        (KeyButMask::CONTROL, Modifier::Control),
        (KeyButMask::SHIFT, Modifier::Shift),
        (KeyButMask::MOD1, Modifier::Option),
        (KeyButMask::MOD4, Modifier::Command),
    ]
    .into_iter()
    .filter_map(|(bit, m)| mask.contains(bit).then_some(m));
    let layer = mods.next();
    if mods.next().is_some() {
        return Ok(None);
    }
    let mut app = COMMON.to_owned();
    if let Some(active) = active {
        let window = || -> Result<Option<Window>> {
            Ok(conn
                .get_property(false, root, active, AtomEnum::WINDOW, 0, 1)?
                .reply()?
                .value32()
                .and_then(|mut ids| ids.next())
                .filter(|&id| id != 0))
        };
        let before = window()?;
        if let Some(id) = before {
            let property =
                conn.get_property(false, id, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?;
            let Ok(value) = property.reply() else {
                return Ok(None);
            };
            if let Some(class) = value
                .value
                .split(|&b| b == 0)
                .nth(1)
                .filter(|s| !s.is_empty())
            {
                app = String::from_utf8_lossy(class).into_owned();
            }
        }
        // A new window must never inherit a shortcut looked up for the old one.
        if before != window()? {
            return Ok(None);
        }
    }
    Ok(Some(Snapshot { app, layer }))
}
