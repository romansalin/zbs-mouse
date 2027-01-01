#!/usr/bin/env python3
"""Integration test for a disposable Linux VM with python-evdev and uinput.

Only touches the test mouse it creates and ZBS Mouse's virtual outputs.
Run with the absolute path to the built zbs-mouse executable.
"""
import argparse
import contextlib
import errno
import json
import os
import select
import subprocess
import tempfile
import time
from pathlib import Path

from evdev import AbsInfo, InputDevice, UInput, ecodes as c


def wait_output(name):
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        for node in Path("/sys/class/input").glob("event*"):
            # sysfs and /dev change separately during hotplug. Recheck the
            # opened device before grabbing a possibly recycled event node.
            try:
                if (node / "device/name").read_text().strip() != name:
                    continue
                with contextlib.ExitStack() as stack:
                    dev = stack.enter_context(contextlib.closing(InputDevice("/dev/input/" + node.name)))
                    if dev.name != name:
                        continue
                    dev.grab()
                    stack.pop_all()
                    return dev
            except OSError as error:
                if error.errno not in (errno.ENOENT, errno.ENODEV, errno.ENXIO):
                    raise
        time.sleep(0.02)
    raise AssertionError("Missing virtual output " + name)


def read(dev, timeout=0.3):
    events = []
    while select.select([dev.fd], [], [], timeout)[0]:
        events.extend((e.type, e.code, e.value) for e in dev.read() if e.type != c.EV_SYN)
        timeout = 0.04
    return events


def expect(dev, wanted):
    got = read(dev)
    assert got == wanted, (dev.name, got, wanted)


def shortcut(*keys):
    return [(c.EV_KEY, k, 1) for k in keys] + [(c.EV_KEY, k, 0) for k in reversed(keys)]


def test_startup(binary, opts, mouse):
    env = dict(os.environ, DISPLAY="broken", XDG_SESSION_TYPE="x11")
    env.pop("WAYLAND_DISPLAY", None)
    result = subprocess.run([binary, "run", *opts, "--seconds", "1"],
                            env=env, text=True, capture_output=True, timeout=4)
    assert result.returncode and "Cannot query the X11 display" in result.stderr, result
    mouse.device.grab()
    mouse.device.ungrab()
    print("PASS invalid X11 display fails before grabbing the mouse")

    env.update(XDG_SESSION_TYPE="wayland", WAYLAND_DISPLAY="wayland-fixture")
    # This simulates Wayland session selection. It does not test a compositor.
    process = subprocess.Popen([binary, "run", *opts, "--profile", "ZbsTestEditor",
                                "--seconds", "6"], env=env, stderr=subprocess.PIPE, text=True)
    try:
        with contextlib.closing(wait_output("ZBS Mouse shortcuts")) as keys, \
             contextlib.closing(wait_output("ZBS Mouse pointer")) as pointer:
            time.sleep(0.4)
            for value in [1, 0]:
                mouse.write(c.EV_KEY, c.BTN_MIDDLE, value)
                mouse.syn()
            expect(keys, shortcut(c.KEY_LEFTCTRL, c.KEY_C))
            expect(pointer, [])
    finally:
        process.terminate()
        _, error = process.communicate(timeout=3)
    assert process.returncode == 0 and "Held keys" in error, error
    print("PASS manual profile ignores Xwayland and warns about held modifiers")

    mouse.write(c.EV_KEY, c.BTN_MIDDLE, 1)
    mouse.syn()
    try:
        result = subprocess.run([binary, "run", *opts, "--seconds", "2"],
                                env=env, text=True, capture_output=True, timeout=4)
        assert result.returncode and "Release all buttons" in result.stderr, result
    finally:
        mouse.write(c.EV_KEY, c.BTN_MIDDLE, 0)
        mouse.syn()
    print("PASS a button held at startup prevents exclusive access")


def test_x11_without_manager(binary, opts, mouse):
    # Use a separate display so the existing desktop remains running.
    with contextlib.ExitStack() as stack:
        reader, writer = os.pipe()
        with os.fdopen(reader) as pipe, os.fdopen(writer, "w"):
            display = stack.enter_context(subprocess.Popen(
                ["Xvfb", "-displayfd", str(writer), "-nolisten", "tcp"],
                pass_fds=(writer,)))
            stack.callback(display.terminate)
            assert select.select([reader], [], [], 3)[0], "Xvfb failed to start"
            number = pipe.readline().strip()
        env = dict(os.environ, DISPLAY=":" + number, XDG_SESSION_TYPE="x11")
        env.pop("WAYLAND_DISPLAY", None)
        process = stack.enter_context(subprocess.Popen(
            [binary, "run", *opts, "--seconds", "8"], stderr=subprocess.PIPE, text=True, env=env))
        stack.callback(process.terminate)
        keys = stack.enter_context(contextlib.closing(wait_output("ZBS Mouse shortcuts")))
        pointer = stack.enter_context(contextlib.closing(wait_output("ZBS Mouse pointer")))
        time.sleep(0.45)

        def middle():
            for value in [1, 0]:
                mouse.write(c.EV_KEY, c.BTN_MIDDLE, value)
                mouse.syn()

        middle()
        expect(keys, [])
        expect(pointer, shortcut(c.BTN_MIDDLE))
        print("PASS no identifiable X11 app preserves the original click")

        with subprocess.Popen(["xterm", "-class", "ZbsTestEditor"], env=env) as terminal:
            try:
                window = subprocess.check_output(
                    ["xdotool", "search", "--sync", "--onlyvisible", "--class", "^ZbsTestEditor$"],
                    text=True, env=env, timeout=4).splitlines()[-1]
                subprocess.run(["xdotool", "windowfocus", "--sync", window],
                               env=env, check=True, timeout=3)
                middle()
                expect(keys, shortcut(c.KEY_LEFTCTRL, c.KEY_C))
                expect(pointer, [])
            finally:
                terminal.terminate()
        print("PASS X11 app profile works without _NET_ACTIVE_WINDOW")

        display.terminate()
        display.wait(timeout=3)
        mouse.write(c.EV_KEY, c.BTN_MIDDLE, 1)
        mouse.write(c.EV_REL, c.REL_X, 7)
        mouse.syn()
        mouse.write(c.EV_KEY, c.BTN_MIDDLE, 0)
        mouse.syn()
        _, error = process.communicate(timeout=3)
        assert process.returncode and "X11 connection closed" in error, error
        mouse.device.grab()
        mouse.device.ungrab()
    print("PASS X11 disconnect stops the engine and releases the original device")


def test_absolute_pointer(binary, directory):
    axis = AbsInfo(0, 0, 32767, 0, 0, 0)
    caps = {
        c.EV_ABS: [(c.ABS_X, axis), (c.ABS_Y, axis)],
        c.EV_KEY: [c.BTN_LEFT, c.BTN_RIGHT, c.BTN_MIDDLE],
        c.EV_REL: [c.REL_WHEEL, c.REL_WHEEL_HI_RES],
    }
    name = "QEMU QEMU USB Tablet"
    for model, vendor in (("Other tablet", 0x0627), (name, 0x1234)):
        with UInput(caps, name=model, vendor=vendor, product=1) as tablet:
            result = subprocess.run(
                [binary, "probe", "--device", tablet.device.path, "--seconds", "1"],
                capture_output=True, text=True, timeout=3)
            assert result.returncode and "No accessible mouse" in result.stderr, result
    with contextlib.ExitStack() as stack:
        tablet = stack.enter_context(UInput(caps, name=name, vendor=0x0627, product=1))
        opts = ["--device", tablet.device.path, "--config", str(directory / "tablet.json")]
        subprocess.run([binary, "init", *opts], check=True)
        process = stack.enter_context(subprocess.Popen(
            [binary, "run", *opts, "--profile", "*", "--seconds", "6"]))
        stack.callback(process.terminate)
        keys = stack.enter_context(contextlib.closing(wait_output("ZBS Mouse shortcuts")))
        pointer = stack.enter_context(contextlib.closing(wait_output("ZBS Mouse pointer")))
        # X changes during discovery. A later movement of Y alone must keep X.
        coords = [(c.EV_ABS, c.ABS_X, 9001), (c.EV_ABS, c.ABS_Y, 23)]
        tablet.write(*coords[0])
        tablet.syn()
        time.sleep(0.45)
        assert pointer.absinfo(c.ABS_X).value == 9001, "Stale X coordinate after grab"
        print("PASS tablet resynchronizes the coordinate changed before grab")
        tablet.write(*coords[1])
        tablet.write(c.EV_KEY, c.BTN_MIDDLE, 1)
        tablet.syn()
        tablet.write(c.EV_KEY, c.BTN_MIDDLE, 0)
        tablet.syn()
        expect(keys, shortcut(c.KEY_LEFTCTRL, c.KEY_T))
        expect(pointer, coords)
        assert (pointer.absinfo(c.ABS_X).value, pointer.absinfo(c.ABS_Y).value) == (9001, 23)
    print("PASS QEMU tablet preserves absolute coordinates, other tablets are excluded")


def test_profiles(binary, opts, mouse):
    """Use a private X11 display with an EWMH window manager."""
    with contextlib.ExitStack() as stack:
        def spawn(*args):
            child = stack.enter_context(subprocess.Popen(args))
            stack.callback(child.terminate)
            return child

        def activate(name):
            window = subprocess.check_output(
                ["xdotool", "search", "--onlyvisible", "--class", "^" + name + "$"],
                text=True, timeout=2,
            ).splitlines()[-1]
            subprocess.run(["xdotool", "windowactivate", "--sync", window], check=True, timeout=3)

        for name in ("ZbsTestEditor", "ZbsTestBrowser"):
            spawn("xterm", "-class", name, "-T", name)
        process = spawn(binary, "run", *opts, "--seconds", "15")
        keys = stack.enter_context(contextlib.closing(wait_output("ZBS Mouse shortcuts")))
        pointer = stack.enter_context(contextlib.closing(wait_output("ZBS Mouse pointer")))
        time.sleep(0.55)
        for name, target in (("ZbsTestBrowser", c.KEY_T), ("ZbsTestEditor", c.KEY_C),
                             ("ZbsTestBrowser", c.KEY_T)):
            activate(name)
            for value in [1, 0]:
                mouse.write(c.EV_KEY, c.BTN_MIDDLE, value)
                mouse.syn()
            expect(keys, shortcut(c.KEY_LEFTCTRL, target))
            expect(pointer, [])
        assert process.poll() is None
        print("PASS X11 focus switches Middle between Ctrl+T, Ctrl+C and Ctrl+T")
        activate("ZbsTestEditor")
        for button, arrow in [(c.BTN_SIDE, c.KEY_LEFT), (c.BTN_EXTRA, c.KEY_RIGHT)]:
            for value in (1, 0):
                mouse.write(c.EV_KEY, button, value)
                mouse.syn()
            expect(keys, shortcut(c.KEY_LEFTCTRL, c.KEY_LEFTALT, arrow))
            expect(pointer, [])
        print("PASS side buttons send Ctrl+Alt+Left and Ctrl+Alt+Right")
        subprocess.run(["xdotool", "keydown", "Shift_L"], check=True)
        try:
            for code in [c.BTN_MIDDLE, c.BTN_SIDE]:
                for value in [1, 0]:
                    mouse.write(c.EV_KEY, code, value)
                    mouse.syn()
            # Shift + NewTab would send ReopenTab. Shift + ReopenTab is valid.
            expect(pointer, shortcut(c.BTN_MIDDLE))
            expect(keys, shortcut(c.KEY_LEFTCTRL, c.KEY_T))
        finally:
            subprocess.run(["xdotool", "keyup", "Shift_L"], check=True)
        print("PASS physical modifiers do not produce the wrong chord")


def main(binary, directory, x11):
    if x11:
        # The caller may have launched the private X display from Wayland.
        os.environ["XDG_SESSION_TYPE"] = "x11"
        os.environ.pop("WAYLAND_DISPLAY", None)
    test_absolute_pointer(binary, directory)
    caps = {
        c.EV_KEY: [c.BTN_LEFT, c.BTN_RIGHT, c.BTN_MIDDLE, c.BTN_SIDE, c.BTN_EXTRA],
        c.EV_REL: [c.REL_X, c.REL_Y, c.REL_WHEEL, c.REL_HWHEEL, c.REL_HWHEEL_HI_RES],
    }
    config = directory / "settings.json"
    composite = {**caps, c.EV_KEY: caps[c.EV_KEY] + [c.KEY_A]}
    with UInput(composite, name="ZBS composite fixture") as mixed:
        result = subprocess.run([binary, "probe", "--device", mixed.device.path, "--seconds", "1"],
                                capture_output=True, text=True, timeout=3)
        assert result.returncode and "No accessible mouse" in result.stderr, result
    print("PASS mixed mouse/keyboard devices cannot be probed")
    with UInput(caps, name="ZBS integration fixture", vendor=0xF00D, product=0x1234) as mouse:
        path = mouse.device.path
        opts = ["--config", str(config), "--device", path]
        subprocess.run([binary, "init", *opts], check=True)
        data = json.loads(config.read_text())
        profiles = data["mice"]["f00d:1234"]["profiles"]
        profiles["*"]["shift+middle"] = {"action": "newTab"}
        profiles["*"]["shift+back"] = {"action": "reopenTab"}
        profiles["ZbsTestEditor"] = {"middle": {"action": "copy"}}
        for slot, arrow in [("back", "←"), ("forward", "→")]:
            profiles["ZbsTestEditor"][slot] = {
                "action": "custom",
                "shortcut": {"key": arrow, "modifiers": ["control", "option"]},
            }
        profiles["editor"] = {
            "back": {"action": "disabled"},
            "tiltLeft": {"action": "previousTab"},
            "tiltRight": {"action": "nextTab"},
        }
        config.write_text(json.dumps(data))
        subprocess.run([binary, "check", "--config", str(config)], check=True)
        test_startup(binary, opts, mouse)
        process = subprocess.Popen([binary, "run", *opts, "--profile", "editor", "--seconds", "15"])
        try:
            with contextlib.closing(wait_output("ZBS Mouse shortcuts")) as keys, \
                 contextlib.closing(wait_output("ZBS Mouse pointer")) as pointer:
                def emit(*batch):
                    for event in batch:
                        mouse.write(*event)
                    mouse.syn()

                def click(code):
                    emit((c.EV_KEY, code, 1))
                    emit((c.EV_KEY, code, 0))

                # Both virtual devices exist during the pre-grab grace period.
                # A completed click at that point must not be replayed.
                click(c.BTN_MIDDLE)
                emit((c.EV_REL, c.REL_X, 11), (c.EV_REL, c.REL_HWHEEL, -1))
                time.sleep(0.45)
                expect(keys, [])
                expect(pointer, [])
                print("PASS no replay of clicks during startup")
                click(c.BTN_MIDDLE)
                expect(keys, shortcut(c.KEY_LEFTCTRL, c.KEY_T))
                expect(pointer, [])
                print("PASS middle -> Ctrl+T, original press and release suppressed")
                click(c.BTN_SIDE)
                click(c.BTN_EXTRA)
                click(c.BTN_LEFT)
                click(c.BTN_RIGHT)
                ordinary = [(c.EV_REL, c.REL_X, 5), (c.EV_REL, c.REL_WHEEL, -1)]
                emit(*ordinary)
                expect(pointer, shortcut(c.BTN_EXTRA) + shortcut(c.BTN_LEFT) + shortcut(c.BTN_RIGHT) + ordinary)
                expect(keys, [])
                print("PASS disabled back, pass through forward, primary clicks, motion and vertical wheel")
                for _ in range(2):
                    emit((c.EV_REL, c.REL_HWHEEL, 1), (c.EV_REL, c.REL_HWHEEL_HI_RES, 120))
                emit((c.EV_REL, c.REL_HWHEEL, -1))
                expect(keys, shortcut(c.KEY_LEFTCTRL, c.KEY_TAB) +
                       shortcut(c.KEY_LEFTCTRL, c.KEY_LEFTSHIFT, c.KEY_TAB))
                expect(pointer, [])
                print("PASS tilt left and right with high-resolution duplicate and burst suppression")
                diagonal = [(c.EV_REL, c.REL_HWHEEL, 1), (c.EV_REL, c.REL_WHEEL, -1)]
                emit(*diagonal)
                expect(pointer, diagonal)
                expect(keys, [])
                assert process.poll() is None, "Remapper exited unexpectedly"
        finally:
            process.terminate()
            process.wait(timeout=3)
        assert process.returncode == 0, process.returncode
        mouse.device.grab()
        mouse.device.ungrab()
        print("PASS diagonal wheel unchanged and device released on shutdown")
        if x11:
            test_profiles(binary, opts, mouse)
            test_x11_without_manager(binary, opts, mouse)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    parser.add_argument("--x11", action="store_true")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        main(args.binary, Path(temp), args.x11)
