use anyhow::{Context, Result, bail};
use std::{sync::mpsc, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::xproto::{Atom, AtomEnum, ConnectionExt, InputFocus, KeyButMask, Window},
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

fn focused_window(conn: &impl Connection, root: Window, active: Atom) -> Result<Option<Window>> {
    let active = conn
        .get_property(false, root, active, AtomEnum::WINDOW, 0, 1)?
        .reply()?;
    if let Some(id) = active.value32().and_then(|mut ids| ids.next()) {
        return Ok((id != 0 && id != root).then_some(id));
    }
    // A non-EWMH window manager may focus an application's child window.
    let id = conn.get_input_focus()?.reply()?.focus;
    Ok((id > u32::from(InputFocus::POINTER_ROOT) && id != root).then_some(id))
}

fn window_class(conn: &impl Connection, root: Window, mut id: Window) -> Result<Option<String>> {
    // The focused window may vanish mid-query. Never substitute the common
    // profile for an unknown application that might have an exception.
    for _ in 0..16 {
        let property =
            conn.get_property(false, id, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?;
        let Ok(value) = property.reply() else {
            return Ok(None);
        };
        if !value.value.is_empty() {
            return Ok(value
                .value
                .split(|&b| b == 0)
                .nth(1)
                .filter(|s| !s.is_empty() && value.bytes_after == 0)
                .and_then(|s| std::str::from_utf8(s).ok())
                .map(str::to_owned));
        }
        let Ok(tree) = conn.query_tree(id)?.reply() else {
            return Ok(None);
        };
        if tree.parent == root || tree.parent == 0 {
            break;
        }
        id = tree.parent;
    }
    Ok(None)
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
    let app = if let Some(active) = active {
        let Some(id) = focused_window(conn, root, active)? else {
            return Ok(None);
        };
        let Some(class) = window_class(conn, root, id)? else {
            return Ok(None);
        };
        // A new window must never inherit a shortcut looked up for the old one.
        if focused_window(conn, root, active)? != Some(id) {
            return Ok(None);
        }
        class
    } else {
        COMMON.to_owned()
    };
    Ok(Some(Snapshot { app, layer }))
}
