use crate::{core::*, metrics::wide};
use std::{
    io,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicU8, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{Devices::Communication::*, Foundation::*, Storage::FileSystem::*};
use winreg::{enums::*, RegKey};
pub fn ports() -> Vec<String> {
    let mut out: Vec<String> = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey("HARDWARE\\DEVICEMAP\\SERIALCOMM")
        .map(|k| {
            k.enum_values()
                .filter_map(|x| x.ok())
                .filter_map(|(_, v)| v.to_string().parse::<String>().ok())
                .filter(|s| valid_port(s) && s != "AUTO")
                .collect()
        })
        .unwrap_or_default();
    out.sort_by_key(|s| s.trim_start_matches("COM").parse::<u16>().unwrap_or(0));
    out.dedup();
    out
}
fn candidate_ports() -> Vec<String> {
    let connected = ports();
    let mut out = Vec::new();
    if let Ok(usb) =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SYSTEM\\CurrentControlSet\\Enum\\USB")
    {
        for hw in usb
            .enum_keys()
            .filter_map(|x| x.ok())
            .filter(|s| s.to_ascii_uppercase().starts_with("VID_1A86&PID_5722"))
        {
            if let Ok(device) = usb.open_subkey(&hw) {
                for instance in device.enum_keys().filter_map(|x| x.ok()) {
                    if let Ok(p) = device.open_subkey(format!("{instance}\\Device Parameters")) {
                        if let Ok(s) = p.get_value::<String, _>("PortName") {
                            if connected.contains(&s) {
                                out.push(s);
                            }
                        }
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}
pub fn auto_port() -> Option<String> {
    let p = candidate_ports();
    if p.len() == 1 {
        Some(p[0].clone())
    } else {
        None
    }
}
fn target(c: &Config) -> Option<String> {
    if c.port == "AUTO" {
        auto_port()
    } else if valid_port(&c.port) {
        Some(c.port.clone())
    } else {
        None
    }
}
pub fn off_commands(invert: bool) -> [[u8; 6]; 3] {
    [
        cmd(110, if invert { 255 } else { 0 }, 0, 0, 0),
        cmd(103, 0, 0, 0, 0),
        cmd(108, 0, 0, 0, 0),
    ]
}
pub struct Serial {
    h: HANDLE,
}
impl Drop for Serial {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.h);
        }
    }
}
impl Serial {
    fn open(port: &str) -> io::Result<Self> {
        if !valid_port(port) || port == "AUTO" {
            return Err(io::Error::other("Invalid COM"));
        }
        unsafe {
            let p = wide(&format!("\\\\.\\{port}"));
            let h = CreateFileW(
                p.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
            let a = Self { h };
            if SetupComm(h, 4096, 4096) == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut d: DCB = zeroed();
            d.DCBlength = size_of::<DCB>() as u32;
            if GetCommState(h, &mut d) == 0 {
                return Err(io::Error::last_os_error());
            }
            d.BaudRate = 115200;
            d.ByteSize = 8;
            d.Parity = NOPARITY;
            d.StopBits = ONESTOPBIT;
            d._bitfield = 1 | (1 << 4) | (1 << 12);
            if SetCommState(h, &d) == 0 {
                return Err(io::Error::last_os_error());
            }
            let t = COMMTIMEOUTS {
                ReadIntervalTimeout: 50,
                ReadTotalTimeoutMultiplier: 0,
                ReadTotalTimeoutConstant: 1000,
                WriteTotalTimeoutMultiplier: 0,
                WriteTotalTimeoutConstant: 5000,
            };
            if SetCommTimeouts(h, &t) == 0 {
                return Err(io::Error::last_os_error());
            }
            PurgeComm(
                h,
                PURGE_RXCLEAR | PURGE_RXABORT | PURGE_TXCLEAR | PURGE_TXABORT,
            );
            Ok(a)
        }
    }
    fn write(&self, data: &[u8]) -> io::Result<()> {
        unsafe {
            let mut p = 0;
            while p < data.len() {
                let n = (data.len() - p).min(32768);
                let mut written = 0;
                if WriteFile(
                    self.h,
                    data[p..].as_ptr(),
                    n as u32,
                    &mut written,
                    null_mut(),
                ) == 0
                    || written == 0
                {
                    return Err(io::Error::last_os_error());
                }
                p += written as usize
            }
            Ok(())
        }
    }
    fn flush(&self) -> io::Result<()> {
        unsafe {
            let start = Instant::now();
            loop {
                let mut errors = 0u32;
                let mut stat: COMSTAT = zeroed();
                if ClearCommError(self.h, &mut errors, &mut stat) == 0 {
                    return Err(io::Error::last_os_error());
                }
                if stat.cbOutQue == 0 {
                    return Ok(());
                }
                if start.elapsed() > Duration::from_secs(8) {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "serial drain timeout",
                    ));
                }
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
    fn command(&self, c: u8, x: u16) -> io::Result<()> {
        self.write(&cmd(c, x, 0, 0, 0))?;
        self.flush()
    }
    fn packet(&self, packet: &[u8]) -> io::Result<()> {
        for chunk in wire_chunks(packet) {
            self.write(chunk)?;
        }
        Ok(())
    }
    fn init(&self, brightness: u16) -> io::Result<()> {
        self.command(109, 0)?;
        thread::sleep(Duration::from_millis(450));
        self.command(121, 2)?;
        thread::sleep(Duration::from_millis(150));
        self.command(110, brightness)?;
        thread::sleep(Duration::from_millis(50));
        Ok(())
    }
    fn off(&self, c: &Config) -> io::Result<()> {
        self.flush()?;
        for packet in off_commands(c.invert) {
            self.write(&packet)?;
            self.flush()?;
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct ScreenStatus {
    pub connected: bool,
    pub message: String,
    pub bytes: u64,
    pub frames: u64,
    pub last_regions: u32,
    pub full_frames: u64,
    pub partial_frames: u64,
    pub last_bytes: u64,
    pub transfer_errors: u64,
    pub last_transfer_ms: u64,
    pub deferred_regions: u64,
}
pub struct ScreenWorker {
    pub frame: Arc<Mutex<Option<Frame>>>,
    pub state: Arc<Mutex<ScreenStatus>>,
    pub requests: Arc<AtomicU8>,
    pub stop: Arc<AtomicBool>,
    off_done: Arc<AtomicBool>,
    join: Option<thread::JoinHandle<()>>,
}
impl ScreenWorker {
    pub fn start(config: Arc<Mutex<Config>>) -> Self {
        let frame = Arc::new(Mutex::new(None::<Frame>));
        let state = Arc::new(Mutex::new(ScreenStatus::default()));
        let requests = Arc::new(AtomicU8::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let off_done = Arc::new(AtomicBool::new(false));
        let done = off_done.clone();
        let (f, s, r, t) = (frame.clone(), state.clone(), requests.clone(), stop.clone());
        let join = thread::spawn(move || {
            let mut serial: Option<Serial> = None;
            let mut port = String::new();
            let mut prev: Option<Frame> = None;
            let mut brightness = None;
            let mut paused = false;
            let mut reconnect = Instant::now() - Duration::from_secs(3);
            let mut detect_at = Instant::now() - Duration::from_secs(10);
            let mut chosen = None;
            let status = |ok: bool, msg: String| {
                if let Ok(mut a) = s.lock() {
                    a.connected = ok;
                    a.message = msg;
                }
            };
            while !t.load(Ordering::Relaxed) {
                let c = config.lock().unwrap().clone();
                if !c.enabled {
                    if let Some(a) = serial.take() {
                        let _ = a.off(&c);
                    }
                    if r.swap(0, Ordering::SeqCst) == 2 {
                        done.store(true, Ordering::SeqCst);
                    }
                    prev = None;
                    brightness = None;
                    status(false, "Preview only / Предпросмотр".into());
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
                match r.swap(0, Ordering::SeqCst) {
                    1 => {
                        if let Some(a) = serial.take() {
                            let _ = a.off(&c);
                            let _ = a.command(101, 0);
                        }
                        prev = None;
                        brightness = None;
                        reconnect = Instant::now();
                        paused = false;
                    }
                    2 => {
                        paused = true;
                        prev = None;
                        let result = serial.as_ref().map(|a| a.off(&c));
                        if result.as_ref().is_some_and(|v| v.is_err()) {
                            if let Ok(mut st) = s.lock() {
                                st.transfer_errors += 1;
                                st.message = "LCD off failed".into();
                            }
                        }
                        done.store(true, Ordering::SeqCst);
                    }
                    3 => {
                        paused = false;
                        if let Some(a) = serial.as_ref() {
                            let _ = a.command(109, 0);
                            thread::sleep(Duration::from_millis(150));
                        }
                        brightness = None;
                        prev = None;
                    }
                    _ => {}
                }
                if paused {
                    status(serial.is_some(), "Display asleep / Экран выключен".into());
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
                if detect_at.elapsed() >= Duration::from_secs(2)
                    || chosen
                        .as_ref()
                        .is_some_and(|p: &String| c.port != "AUTO" && *p != c.port)
                {
                    chosen = target(&c);
                    detect_at = Instant::now();
                }
                if serial.is_some() && chosen.as_ref() != Some(&port) {
                    serial.take();
                    prev = None;
                    brightness = None;
                }
                if serial.is_none() {
                    if reconnect.elapsed() < Duration::from_secs(2) {
                        thread::sleep(Duration::from_millis(100));
                        continue;
                    }
                    reconnect = Instant::now();
                    if let Some(p) = chosen.as_ref() {
                        match Serial::open(p).and_then(|a| {
                            a.init(c.brightness_byte())?;
                            Ok(a)
                        }) {
                            Ok(a) => {
                                serial = Some(a);
                                port = p.clone();
                                prev = None;
                                brightness = Some(c.brightness_byte());
                                status(true, format!("{port} • RGB565"));
                            }
                            Err(e) => status(false, format!("{p}: {e}")),
                        }
                    } else {
                        status(
                            false,
                            "AUTO: no single supported USB / Нет одного совместимого USB".into(),
                        )
                    }
                }
                if let Some(a) = serial.as_ref() {
                    let result = (|| -> io::Result<()> {
                        if brightness != Some(c.brightness_byte()) {
                            a.command(110, c.brightness_byte())?;
                            brightness = Some(c.brightness_byte());
                        }
                        let fresh = f.lock().unwrap().take();
                        if let Some(img) = fresh {
                            let all = dirty_areas(prev.as_ref(), &img);
                            let regions = budget_regions(&all);
                            let start = Instant::now();
                            let mut count = 0u64;
                            for region in &regions {
                                if t.load(Ordering::Relaxed) || r.load(Ordering::Relaxed) != 0 {
                                    prev = None;
                                    return Ok(());
                                }
                                let bytes = region_packet(&img.pixels, *region);
                                a.packet(&bytes)?;
                                count += bytes.len() as u64;
                            }
                            if !regions.is_empty() {
                                a.flush()?;
                            }
                            if all.len() == regions.len() {
                                prev = Some(img);
                            } else if let Some(old) = prev.as_mut() {
                                apply_sent(old, &img, &regions);
                            }
                            if !regions.is_empty() {
                                let mut st = s.lock().unwrap();
                                st.last_transfer_ms = start.elapsed().as_millis() as u64;
                                st.deferred_regions +=
                                    all.len().saturating_sub(regions.len()) as u64;
                                st.bytes = st.bytes.saturating_add(count);
                                st.frames += 1;
                                st.last_regions = regions.len() as u32;
                                st.last_bytes = count;
                                if regions == [FULL] {
                                    st.full_frames += 1
                                } else {
                                    st.partial_frames += 1
                                }
                            }
                        }
                        Ok(())
                    })();
                    if let Err(e) = result {
                        if let Ok(mut st) = s.lock() {
                            st.transfer_errors += 1;
                        }
                        status(false, format!("{port}: {e}"));
                        serial.take();
                        prev = None;
                        brightness = None;
                        reconnect = Instant::now();
                    }
                }
                thread::sleep(Duration::from_millis(30));
            }
            if !paused {
                if let Some(a) = serial {
                    if let Ok(c) = config.lock() {
                        let _ = a.off(&c);
                    }
                }
            }
        });
        Self {
            frame,
            state,
            requests,
            stop,
            off_done,
            join: Some(join),
        }
    }
    pub fn submit(&self, data: Frame) {
        *self.frame.lock().unwrap() = Some(data);
    }
    pub fn request(&self, v: u8) {
        self.requests.store(v, Ordering::SeqCst);
    }
    pub fn request_off_wait(&self, timeout: Duration) -> bool {
        self.off_done.store(false, Ordering::SeqCst);
        self.request(2);
        let start = Instant::now();
        while !self.off_done.load(Ordering::SeqCst) && start.elapsed() < timeout {
            thread::sleep(Duration::from_millis(10));
        }
        self.off_done.load(Ordering::SeqCst)
    }
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}
impl Drop for ScreenWorker {
    fn drop(&mut self) {
        self.shutdown()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detect_does_not_open() {
        assert!(ports().iter().all(|x| valid_port(x)));
        if let Some(x) = auto_port() {
            assert!(ports().contains(&x));
        }
    }
}

pub fn physical_probe(port: &str, small: bool) -> io::Result<String> {
    let s = Serial::open(port)?;
    s.init(38)?;
    let mut pixels = vec![0u16; W * H];
    let area = if small {
        Region {
            x: 16,
            y: 20,
            w: 160,
            h: 90,
        }
    } else {
        FULL
    };
    for y in area.y..area.y + area.h {
        for x in area.x..area.x + area.w {
            let rgb = if (y - area.y) < area.h / 3 {
                0xff0000
            } else if (y - area.y) < area.h * 2 / 3 {
                0x00ff00
            } else {
                0x0000ff
            };
            pixels[y * W + x] = rgb565(rgb)
        }
    }
    let p = region_packet(&pixels, area);
    s.packet(&p)?;
    s.flush()?;
    Ok(format!(
        "COM {port} write {} bytes, rectangle {}x{} at {},{}; red/green/blue bands",
        p.len(),
        area.w,
        area.h,
        area.x,
        area.y
    ))
}
pub fn physical_send_once(port: &str, pixels: &[u16]) -> io::Result<String> {
    let s = Serial::open(port)?;
    s.init(38)?;
    let p = region_packet(pixels, FULL);
    s.packet(&p)?;
    s.flush()?;
    Ok(format!(
        "COM {port} one full dashboard {} bytes; closed",
        p.len()
    ))
}
#[cfg(test)]
mod shutdown_tests {
    use super::*;
    #[test]
    fn off_protocol_exact() {
        assert_eq!(
            off_commands(true),
            [
                [63, 192, 0, 0, 0, 110],
                [0, 0, 0, 0, 0, 103],
                [0, 0, 0, 0, 0, 108]
            ]
        );
        assert_eq!(off_commands(false)[0], [0, 0, 0, 0, 0, 110]);
    }
    #[test]
    fn disabled_worker_acknowledges_off() {
        let mut w = ScreenWorker::start(Arc::new(Mutex::new(Config::default())));
        assert!(w.request_off_wait(Duration::from_secs(1)));
        w.shutdown();
    }
}
