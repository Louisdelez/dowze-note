//! Virtual stylus for the Android emulator (test tool, needs `adb root`).
//!
//! `adb shell input stylus motionevent` injects one sample per process launch (≈ 0.5 s apart),
//! which nb-ink rightly reads as "pen held still" and straightens. This tool creates a real
//! input device through `/dev/uinput` (direct-touch stylus: `BTN_TOOL_PEN`, pressure, tilt) and
//! plays strokes at 120 Hz, so the whole chain — kernel → InputFlinger → `MotionEvent` (with
//! historical samples) → Dowze Note's hook → nb-ink — is exercised as with a real pen.
//!
//! Usage: `stylus-inject <width> <height> <stroke-file> [finger]`; the file has one sample per
//! line, `x y pressure(0..1) tilt_x tilt_y` (degrees), and blank lines between strokes. With
//! `finger`, the device is a touchscreen finger instead (TalkBack's explore-by-touch tests:
//! a one-sample stroke is a tap).

use std::io::Write;

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const EV_ABS: u16 = 0x03;
const SYN_REPORT: u16 = 0;
const BTN_TOUCH: u16 = 0x14a;
const BTN_TOOL_PEN: u16 = 0x140;
const BTN_TOOL_FINGER: u16 = 0x145;
const ABS_X: u16 = 0x00;
const ABS_Y: u16 = 0x01;
const ABS_PRESSURE: u16 = 0x18;
const ABS_TILT_X: u16 = 0x1a;
const ABS_TILT_Y: u16 = 0x1b;
const INPUT_PROP_DIRECT: u32 = 0x01;
const BUS_VIRTUAL: u16 = 0x06;

// ioctls (Linux, _IOW('U', n, int) and friends).
const UI_SET_EVBIT: libc::c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: libc::c_ulong = 0x4004_5565;
const UI_SET_ABSBIT: libc::c_ulong = 0x4004_5567;
const UI_SET_PROPBIT: libc::c_ulong = 0x4004_556e;
const UI_DEV_SETUP: libc::c_ulong = 0x405c_5503;
const UI_ABS_SETUP: libc::c_ulong = 0x401c_5504;
const UI_DEV_CREATE: libc::c_ulong = 0x5501;
const UI_DEV_DESTROY: libc::c_ulong = 0x5502;

#[repr(C)]
struct InputId {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

#[repr(C)]
struct UinputSetup {
    id: InputId,
    name: [u8; 80],
    ff_effects_max: u32,
}

#[repr(C)]
#[derive(Default)]
struct AbsInfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

#[repr(C)]
struct UinputAbsSetup {
    code: u16,
    _pad: u16,
    absinfo: AbsInfo,
}

#[repr(C)]
struct InputEvent {
    tv_sec: libc::c_long,
    tv_usec: libc::c_long,
    kind: u16,
    code: u16,
    value: i32,
}

fn emit(f: &mut std::fs::File, kind: u16, code: u16, value: i32) {
    let ev = InputEvent { tv_sec: 0, tv_usec: 0, kind, code, value };
    let bytes = unsafe { std::slice::from_raw_parts(&ev as *const InputEvent as *const u8, std::mem::size_of::<InputEvent>()) };
    f.write_all(bytes).expect("écriture uinput");
}

fn abs(fd: i32, code: u16, min: i32, max: i32, res: i32) {
    let s = UinputAbsSetup { code, _pad: 0, absinfo: AbsInfo { minimum: min, maximum: max, resolution: res, ..Default::default() } };
    unsafe { libc::ioctl(fd, UI_ABS_SETUP as _, &s) };
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage : stylus-inject <largeur> <hauteur> <fichier de traits>");
        std::process::exit(2);
    }
    let (w, h): (i32, i32) = (args[1].parse().unwrap(), args[2].parse().unwrap());
    let text = std::fs::read_to_string(&args[3]).expect("fichier de traits");
    let tool = if args.get(4).map(String::as_str) == Some("finger") { BTN_TOOL_FINGER } else { BTN_TOOL_PEN };
    let mut f = std::fs::OpenOptions::new().write(true).open("/dev/uinput").expect("/dev/uinput (adb root ?)");
    use std::os::fd::AsRawFd;
    let fd = f.as_raw_fd();
    unsafe {
        libc::ioctl(fd, UI_SET_EVBIT as _, EV_KEY as libc::c_int);
        libc::ioctl(fd, UI_SET_EVBIT as _, EV_ABS as libc::c_int);
        libc::ioctl(fd, UI_SET_KEYBIT as _, BTN_TOUCH as libc::c_int);
        libc::ioctl(fd, UI_SET_KEYBIT as _, tool as libc::c_int);
        for c in [ABS_X, ABS_Y, ABS_PRESSURE, ABS_TILT_X, ABS_TILT_Y] {
            libc::ioctl(fd, UI_SET_ABSBIT as _, c as libc::c_int);
        }
        libc::ioctl(fd, UI_SET_PROPBIT as _, INPUT_PROP_DIRECT as libc::c_int);
    }
    abs(fd, ABS_X, 0, w - 1, 10);
    abs(fd, ABS_Y, 0, h - 1, 10);
    abs(fd, ABS_PRESSURE, 0, 4095, 0);
    abs(fd, ABS_TILT_X, -60, 60, 0);
    abs(fd, ABS_TILT_Y, -60, 60, 0);
    let mut name = [0u8; 80];
    name[..14].copy_from_slice(if tool == BTN_TOOL_FINGER { b"Dowze Note finger\0\0" } else { b"Dowze Note stylus\0\0" });
    let setup = UinputSetup { id: InputId { bustype: BUS_VIRTUAL, vendor: 0x1d6b, product: 0x0e7c, version: 1 }, name, ff_effects_max: 0 };
    unsafe {
        libc::ioctl(fd, UI_DEV_SETUP as _, &setup);
        libc::ioctl(fd, UI_DEV_CREATE as _);
    }
    // Let InputFlinger discover the device.
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let frame = std::time::Duration::from_micros(8333);
    let mut down = false;
    let mut samples = 0;
    for line in text.lines().chain(std::iter::once("")) {
        let v: Vec<f32> = line.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if v.len() < 2 {
            if down {
                emit(&mut f, EV_ABS, ABS_PRESSURE, 0);
                emit(&mut f, EV_KEY, BTN_TOUCH, 0);
                emit(&mut f, EV_KEY, tool, 0);
                emit(&mut f, EV_SYN, SYN_REPORT, 0);
                down = false;
                std::thread::sleep(std::time::Duration::from_millis(if tool == BTN_TOOL_FINGER { 90 } else { 150 }));
            }
            continue;
        }
        let p = v.get(2).copied().unwrap_or(0.6);
        emit(&mut f, EV_ABS, ABS_X, v[0] as i32);
        emit(&mut f, EV_ABS, ABS_Y, v[1] as i32);
        emit(&mut f, EV_ABS, ABS_PRESSURE, (p.clamp(0.0, 1.0) * 4095.0) as i32);
        emit(&mut f, EV_ABS, ABS_TILT_X, v.get(3).copied().unwrap_or(0.0) as i32);
        emit(&mut f, EV_ABS, ABS_TILT_Y, v.get(4).copied().unwrap_or(0.0) as i32);
        if !down {
            emit(&mut f, EV_KEY, tool, 1);
            emit(&mut f, EV_KEY, BTN_TOUCH, 1);
            down = true;
        }
        emit(&mut f, EV_SYN, SYN_REPORT, 0);
        samples += 1;
        std::thread::sleep(frame);
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
    unsafe { libc::ioctl(fd, UI_DEV_DESTROY as _) };
    println!("{samples} échantillons injectés");
}
