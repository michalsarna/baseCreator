//! The link to a controller (GRBL, Marlin, Smoothieware) over a serial port or a TCP socket, running on a worker
//! thread: streaming of jobs with the character-counting protocol, immediate lines, realtime bytes and status polling.
//! A plotter that does not speak G-code (EBB, HPGL) gets the same G-code, turned into its own commands line by line (`Plot`).
//! Shared by every program that talks to a machine.
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use base_core::machine::StatusPoll;
use base_core::machine::Controller;
use std::time::{Duration, Instant};

/// Where to connect.
#[derive(Clone, Debug)]
pub enum Target {
    /// `release_dtr`: clear DTR once the port is open (`Connection::release_dtr`).
    Serial { port: String, baud: u32, release_dtr: bool },
    /// A raw TCP socket, e.g. `ser2net` on a Raspberry Pi.
    Tcp { host: String, port: u16 },
    /// Tests: a TCP socket on this computer that the worker treats as a USB port (it waits for the boot banner).
    #[cfg(test)]
    TcpAsUsb { port: u16 },
}

impl Target {
    fn label(&self) -> String {
        match self {
            Target::Serial { port, baud, .. } => format!("{port} @ {baud}"),
            Target::Tcp { host, port } => format!("{host}:{port}"),
            #[cfg(test)]
            Target::TcpAsUsb { port } => format!("127.0.0.1:{port}"),
        }
    }
}

/// What the system says when it cannot reach an address, with what to do about the case that looks like a broken network and is not:
/// macOS refuses a program the local network until it is allowed in the settings, and a newly built program has to be allowed again.
pub fn explain_net_error(msg: &str) -> String {
    if cfg!(target_os = "macos") && msg.contains("os error 65") {
        format!("{msg}. {}", crate::i18n::tr("macOS may be blocking this program: allow it in System Settings, Privacy & Security, Local Network."))
    } else {
        msg.to_string()
    }
}

/// A byte stream to the controller: a serial port or a TCP socket.
trait Link: Read + Write + Send {}
impl<T: Read + Write + Send> Link for T {}

/// How long a read waits for something to come: short, the worker has other things to do.
const READ_WAIT: Duration = Duration::from_millis(5);
/// How long a line may take to go out before the connection counts as lost.
const WRITE_WAIT: Duration = Duration::from_secs(3);

/// A stream whose reads and writes share one time limit, as those of a serial port do.
trait TimeLimit: Read + Write + Send {
    fn limit(&mut self, d: Duration) -> std::io::Result<()>;
}

impl TimeLimit for Box<dyn serialport::SerialPort> {
    fn limit(&mut self, d: Duration) -> std::io::Result<()> {
        self.set_timeout(d).map_err(Into::into)
    }
}

/// A serial port whose lines have time to go out. The limit of the port is that of a read; on Windows a write that
/// takes longer than it ends as an error (or with nothing taken), and a slow USB driver needs longer now and then: that
/// is not a lost connection. The limit is raised for the write instead of writing again after an error, because the
/// error does not say how much of the line has gone.
/// `write` keeps the short limit: a plotter whose buffer is full takes a part and the worker goes on (`plot_send`).
struct SerialLink<P>(P);

impl<P: TimeLimit> Read for SerialLink<P> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl<P: TimeLimit> Write for SerialLink<P> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
    fn write_all(&mut self, mut buf: &[u8]) -> std::io::Result<()> {
        let end = Instant::now() + WRITE_WAIT;
        self.0.limit(WRITE_WAIT)?;
        let mut sent = Ok(());
        while !buf.is_empty() {
            match self.0.write(buf) {
                Ok(n) if n > 0 => buf = &buf[n..],
                Ok(_) if Instant::now() < end => std::thread::sleep(Duration::from_millis(1)),
                Ok(_) => {
                    sent = Err(std::io::ErrorKind::TimedOut.into());
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => {
                    sent = Err(e);
                    break;
                }
            }
        }
        self.0.limit(READ_WAIT)?;
        sent
    }
}

fn open_link(t: &Target, flow: base_core::plotter::FlowControl) -> Result<(Box<dyn Link>, bool), String> {
    use base_core::plotter::FlowControl;
    match t {
        Target::Serial { port, baud, release_dtr } => {
            let flow = match flow {
                FlowControl::Hardware => serialport::FlowControl::Hardware,
                FlowControl::Software => serialport::FlowControl::Software,
                FlowControl::None => serialport::FlowControl::None,
            };
            let mut p = serialport::new(port, *baud).timeout(READ_WAIT).flow_control(flow).open().map_err(|e| e.to_string())?;
            if *release_dtr {
                // Some boards (an Arduino Mega on macOS) stay in reset while DTR is set; dropping it lets them start. Off by
                // default: on an ESP32 board DTR and RTS drive the reset, and DTR alone low can hold it in reset instead.
                let _ = p.write_data_terminal_ready(false);
            }
            Ok((Box::new(SerialLink(p)) as Box<dyn Link>, false))
        }
        Target::Tcp { host, port } => {
            use std::net::{TcpStream, ToSocketAddrs};
            let addrs = (host.as_str(), *port).to_socket_addrs().map_err(|e| e.to_string())?;
            let mut last = "no address".to_string();
            for a in addrs {
                match TcpStream::connect_timeout(&a, Duration::from_secs(4)) {
                    Ok(s) => {
                        let _ = s.set_nodelay(true);
                        let _ = s.set_read_timeout(Some(READ_WAIT));
                        let _ = s.set_write_timeout(Some(WRITE_WAIT));
                        return Ok((Box::new(s), true));
                    }
                    Err(e) => last = explain_net_error(&e.to_string()),
                }
            }
            Err(last)
        }
        #[cfg(test)]
        Target::TcpAsUsb { port } => {
            let (link, _) = open_link(&Target::Tcp { host: "127.0.0.1".into(), port: *port }, flow)?;
            Ok((link, false))
        }
    }
}

pub enum Cmd {
    Connect { target: Target, controller: Controller, streaming: base_core::machine::Streaming },
    Disconnect,
    /// A single immediate line (jog, $H, ...), queued ahead of any running job.
    Line(String),
    /// Stream a whole job.
    Job(Vec<String>),
    /// Single-byte realtime command: `?`, `!`, `~`, 0x18.
    Realtime(u8),
    /// Soft reset and drop everything queued.
    Abort,
    /// Stop the job at its pauses (M0, M6) instead of sending them: the controller finishes what it has, the link tells
    /// the program (`Evt::Barrier`) and waits for `Continue`. Off by default.
    Barriers(bool),
    /// Go on with a job that stopped at a pause.
    Continue,
    /// How to talk to a plotter that does not speak G-code; used by the next `Connect` to an EBB or HPGL controller.
    Plotter(base_core::plotter::Setup),
    /// The lines of the job before which it may stop for a photo (`base_core::photo_park::stop_points`); sent after its `Job`.
    PhotoStops(Vec<bool>),
    /// Stop the job at its next stop point for a photo (`Evt::PhotoStop`); false: not any more.
    PhotoArm(bool),
    /// Say (`Evt::PhotoReady`) when everything sent before is done and the machine stands still.
    PhotoWait,
    /// An HPGL plotter lifts the pen and goes aside with the commands of its device (`HpglCommands::park`).
    PlotterPark,
    /// Go on with a job that stopped for a photo.
    PhotoContinue,
}

/// Direction of a console line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// Message from the application itself.
    Info,
    /// Sent to the controller.
    Tx,
    /// Received from the controller.
    Rx,
    /// Sent to the controller, typed by the user in the console. Only the console makes these, out of `Tx`.
    User,
}

#[derive(Clone)]
pub struct ConsoleLine {
    pub dir: Dir,
    pub text: String,
    /// Part of the periodic `?` status polling (hidden by default in the console).
    pub poll: bool,
}

impl ConsoleLine {
    pub fn info(text: impl Into<String>) -> Self {
        ConsoleLine { dir: Dir::Info, text: text.into(), poll: false }
    }
}

pub enum Evt {
    Log(String),
    /// A line that crossed the serial port.
    Traffic(ConsoleLine),
    Connected(bool),
    Status { state: String, x: f64, y: f64, z: f64 },
    Progress { done: usize, total: usize },
    /// The full status report of a GRBL controller (the simple `Status` is sent too).
    Report(base_core::grbl_status::Report),
    /// The job reached a pause and waits: `text` is the line (`M0 (Change the bit to: V-bit)`), `line` its number.
    Barrier { text: String, line: usize },
    /// A job is running, the controller has not answered for `secs` and the machine is not moving.
    Stalled { secs: u64, state: String },
    /// The job stopped for a photo before its line `line` (0-based), with the machine standing; it waits for `PhotoContinue`.
    PhotoStop { line: usize },
    /// What was sent before `PhotoWait` is done and the machine stands still.
    PhotoReady,
}

pub struct LaserLink {
    tx: Sender<Cmd>,
    rx: Receiver<Evt>,
}

impl LaserLink {
    pub fn spawn(ctx: egui::Context) -> Self {
        Self::spawn_with(ctx, STALL_AFTER)
    }
    /// `stall` is how long a job may wait for an answer, with the machine standing still, before it is reported.
    pub fn spawn_with(ctx: egui::Context, stall: Duration) -> Self {
        let (tx, wrx) = channel();
        let (wtx, rx) = channel();
        std::thread::spawn(move || worker(wrx, wtx, ctx, stall));
        Self { tx, rx }
    }
    pub fn send(&self, c: Cmd) {
        let _ = self.tx.send(c);
    }
    pub fn poll(&self) -> Vec<Evt> {
        let mut v = vec![];
        while let Ok(e) = self.rx.try_recv() {
            v.push(e);
        }
        v
    }
}

/// A serial port with the USB ids of the device behind it, when it is a USB one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortInfo {
    pub name: String,
    pub usb: Option<(u16, u16)>,
}

impl PortInfo {
    /// "/dev/ttyUSB0 (1a86:7523)".
    pub fn label(&self) -> String {
        match self.usb {
            Some((v, p)) => format!("{} ({:04x}:{:04x})", self.name, v, p),
            None => self.name.clone(),
        }
    }
}

pub fn list_port_info() -> Vec<PortInfo> {
    serialport::available_ports()
        .map(|p| {
            p.into_iter()
                .map(|x| PortInfo {
                    usb: match &x.port_type {
                        serialport::SerialPortType::UsbPort(u) => Some((u.vid, u.pid)),
                        _ => None,
                    },
                    name: x.port_name,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The port to open: `spec` is a port name, or `VID:PID`; `usb_id` is the USB device the profile is bound to. A bound
/// profile keeps its port while that still has the right ids, and otherwise follows the ids to the port that has them
/// now (the name changes after a restart or another socket).
pub fn resolve_port(spec: &str, usb_id: &str, ports: &[PortInfo]) -> String {
    let by_id = |id: (u16, u16)| ports.iter().find(|p| p.usb == Some(id)).map(|p| p.name.clone());
    if let Some(id) = base_core::machine::parse_usb_id(spec) {
        return by_id(id).unwrap_or_else(|| spec.to_string());
    }
    if let Some(id) = base_core::machine::parse_usb_id(usb_id) {
        if ports.iter().any(|p| p.name == spec && p.usb == Some(id)) {
            return spec.to_string();
        }
        if let Some(name) = by_id(id) {
            return name;
        }
    }
    spec.to_string()
}

/// Remove comments/blank lines so only real commands get streamed.
pub fn clean_gcode(text: &str) -> Vec<String> {
    text.lines().map(clean_line).filter(|l| !l.is_empty()).collect()
}

/// A line to send: without its `;` comment, except the two the sending needs, put in brackets (which the controller skips): the start
/// of a layer (`; Layer: Cut` → `(Layer: Cut)`, where a photo of the time-lapse is taken, `layer_marks`) and the words of a stop
/// (`M0 ; Change the pen to: red` → `M0 (Change the pen to: red)`, what the program asks the person to do).
fn clean_line(line: &str) -> String {
    let (code, comment) = match line.split_once(';') {
        Some((c, k)) => (c.trim(), Some(k.trim())),
        None => (line.trim(), None),
    };
    let Some(comment) = comment.filter(|k| !k.is_empty()) else { return code.to_string() };
    let safe = || comment.replace(['(', ')'], " ").trim().to_string();
    let stop = matches!(code.split_whitespace().next().map(str::to_ascii_uppercase).as_deref(), Some("M0" | "M00" | "M1" | "M01"));
    if code.is_empty() && comment.starts_with("Layer:") {
        format!("({})", safe())
    } else if stop && !code.contains('(') {
        format!("{code} ({})", safe())
    } else {
        code.to_string()
    }
}

/// Where the layers of a job begin, as line numbers of the lines sent to the machine (`clean_gcode` of the text): the lines that start
/// with a `(Layer:` comment. The first layer is not in the list (it begins with the job), so the n-th number is also where the n-th layer
/// is done.
pub fn layer_marks(lines: &[String]) -> Vec<usize> {
    lines.iter().enumerate().filter(|(_, l)| l.starts_with("(Layer:")).map(|(i, _)| i).skip(1).collect()
}

/// The same for a G-code text with its comments: a `(Layer: …)` line or a `; layer …` comment starts a layer; the numbers are those of the
/// lines `clean_gcode` leaves.
pub fn layer_marks_in_text(text: &str) -> Vec<usize> {
    let (mut kept, mut marks) = (0usize, vec![]);
    for raw in text.lines() {
        let t = raw.trim_start();
        let semi = t.strip_prefix(';').is_some_and(|c| c.trim_start().to_ascii_lowercase().starts_with("layer"));
        if semi || t.starts_with("(Layer:") {
            marks.push(kept);
        }
        if !raw.split(';').next().unwrap_or("").trim().is_empty() {
            kept += 1;
        }
    }
    marks.into_iter().skip(1).collect()
}

/// The start-up line of GRBL and of the firmware built on it: `Grbl 1.1h ['$' for help]`, `GrblHAL 1.1f ['$' or '$HELP' for
/// help]`, `Grbl 3.7 [FluidNC v3.7.8 (wifi) '$' for help]`.
fn is_banner(line: &str) -> bool {
    let l = line.to_ascii_lowercase();
    l.starts_with("grbl ") || l.starts_with("grblhal ")
}

fn realtime_name(b: u8) -> String {
    match b {
        0x87 => "0x87 (complete status report)".into(),
        0x18 => "0x18 (soft reset)".into(),
        0x85 => "0x85 (jog cancel)".into(),
        b'!' => "! (feed hold)".into(),
        b'~' => "~ (cycle start)".into(),
        b'?' => "?".into(),
        _ => format!("0x{b:02X}"),
    }
}

const RX_BUFFER: usize = 120; // GRBL has 128 bytes; keep a margin.
/// Longest wait for GRBL's start-up banner after a soft reset before streaming anyway.
const BANNER_TIMEOUT: Duration = Duration::from_millis(2500);
/// Longest wait for the banner of a board that restarts when its USB port is opened (an Arduino: bootloader, then
/// GRBL) before it gets a soft reset after all. Bytes sent during the bootloader of an Arduino Mega keep GRBL from
/// starting, so the wait is longer than that bootloader.
const BOOT_WAIT: Duration = Duration::from_millis(3000);

/// What the worker does right after the link is open.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum OnConnect {
    /// Nothing to wait for (Marlin, Smoothieware, the plotters).
    Nothing,
    /// Send the soft reset now and hold every line until the banner it prints (TCP: nothing else restarts the board).
    ResetNow(u8),
    /// USB: opening the port restarts an Arduino. Send nothing (no lines, no status requests) until its banner; a board
    /// that did not restart gets the soft reset after `BOOT_WAIT`.
    WaitForBoot(u8),
}

fn on_connect_plan(c: Controller, tcp: bool) -> OnConnect {
    match c.on_connect() {
        None => OnConnect::Nothing,
        Some(b) if tcp => OnConnect::ResetNow(b),
        Some(b) => OnConnect::WaitForBoot(b),
    }
}
/// How long a running job may wait for an `ok` while the machine stands still before it is reported as stalled.
const STALL_AFTER: Duration = Duration::from_secs(10);

/// Why a line is in the queue; decides how its `ok` is shown in the console.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Job,
    Immediate,
    Poll,
    /// A command of a plotter's own (its start, its stop), sent as it is.
    Raw,
    /// Not sent: the place of a `PhotoWait`.
    Wait,
}

/// The stops of a job for photos.
#[derive(Default)]
struct PhotoHold {
    /// Before which lines of the job it may stop.
    stops: Vec<bool>,
    /// It stops at the next one.
    armed: bool,
    /// It stopped and waits.
    held: bool,
    /// The lines of the job taken from the queue so far: the number of the next one.
    sent: usize,
    /// The line it last stopped before: it does not stop there again once it goes on.
    last: Option<usize>,
}

impl PhotoHold {
    fn stops_before_next(&self) -> bool {
        self.armed && !self.held && self.last != Some(self.sent) && self.stops.get(self.sent) == Some(&true)
    }
}

/// A plotter that does not speak G-code (EBB, HPGL): the lines of the queue are turned into its commands here, and its
/// answers read. The EBB answers every command with `OK` and gets one at a time; an HPGL plotter answers nothing and stops
/// the flow of the port (RTS/CTS or XON/XOFF) when its buffer is full, so a line counts as done once the port took it.
struct Plot {
    tr: base_core::plotter::Translator,
    /// The commands of the line being sent; `true` for the last one of its line (it makes the line done).
    out: VecDeque<(String, Kind, bool)>,
    /// EBB: what was sent and not yet answered.
    waiting: VecDeque<(Kind, bool)>,
    /// HPGL: the bytes of a command the port has not taken yet.
    bytes: Vec<u8>,
    at: usize,
    bytes_of: (Kind, bool),
    /// Held by `!` until `~`: nothing more is sent.
    hold: bool,
    /// What was last reported, so a report goes out only when something changed.
    shown: Option<(String, [f64; 2], bool)>,
    /// EBB: its `OK` means a move is queued, not done; at a pause the board is asked (`QM`) until its motors stand.
    /// `Some(true)`: they stood at the last answer.
    still: Option<bool>,
    asked_at: Option<Instant>,
    /// HPGL: since when the port has taken nothing, and whether that was said.
    stuck_since: Option<Instant>,
    stuck_said: bool,
}

impl Plot {
    fn new(setup: base_core::plotter::Setup) -> Plot {
        let mut tr = base_core::plotter::Translator::new(setup);
        let out = tr.start().into_iter().map(|c| (c, Kind::Raw, true)).collect();
        Plot { tr, out, waiting: VecDeque::new(), bytes: vec![], at: 0, bytes_of: (Kind::Raw, true), hold: false, shown: None, still: None, asked_at: None, stuck_since: None, stuck_said: false }
    }

    fn is_ebb(&self) -> bool {
        self.tr.language() == base_core::plotter::Language::Ebb
    }

    /// Something is sent and not done, or ready to be sent.
    fn busy(&self) -> bool {
        !self.out.is_empty() || !self.waiting.is_empty() || self.at < self.bytes.len()
    }

    /// Stop at once: what waits is dropped, the plotter is told to stop. A command that is half out still goes out whole.
    fn abort(&mut self) {
        self.out.clear();
        self.waiting.clear();
        self.bytes_of = (Kind::Raw, true);
        self.hold = false;
        self.out.extend(self.tr.stop().into_iter().map(|c| (c, Kind::Raw, true)));
    }

    /// A line from the plotter. Returns the kind and the "last" flag of the command it answers, when it is an answer.
    fn answer(&mut self, line: &str) -> Option<(Kind, bool)> {
        if !self.is_ebb() {
            return None;
        }
        if line == "OK" || line.starts_with('!') {
            return Some(self.waiting.pop_front().unwrap_or((Kind::Raw, true)));
        }
        // `QM,0,0,0,0`: nothing runs and nothing is queued. This answer has no `OK` after it.
        if let Some(rest) = line.strip_prefix("QM,") {
            self.still = Some(rest.split(',').all(|v| v.trim() == "0"));
            return Some(self.waiting.pop_front().unwrap_or((Kind::Poll, true)));
        }
        // The answer to `QS` after a stop: where the motors really are.
        self.tr.sync_steps(line);
        None
    }
}

/// Send to a plotter what it can take now; false when the port is gone.
#[allow(clippy::too_many_arguments)]
fn plot_send(pl: &mut Plot, p: &mut dyn Link, queue: &mut VecDeque<(String, Kind)>, held: &mut bool, photo: &mut PhotoHold, barriers: bool, done: &mut usize, total: usize, emit: &dyn Fn(Evt)) -> bool {
    let traffic = |text: String| Evt::Traffic(ConsoleLine { dir: Dir::Tx, text, poll: false });
    let finished = |kind: Kind, last: bool, done: &mut usize| {
        if kind == Kind::Job && last {
            *done += 1;
            emit(Evt::Progress { done: *done, total });
        }
    };
    loop {
        // HPGL: first the rest of a command the port did not take at once (the plotter's buffer is full).
        if pl.at < pl.bytes.len() {
            match p.write(&pl.bytes[pl.at..]) {
                Ok(n) if n > 0 => {
                    pl.at += n;
                    pl.stuck_since = None;
                }
                Ok(_) => {}
                Err(e) if matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted) => {}
                Err(_) => return false,
            }
            if pl.at < pl.bytes.len() {
                // A plotter whose buffer is full takes nothing for a while; one that takes nothing for long is not listening
                // (the flow control does not match, or the cable has no CTS line). Said once.
                let since = *pl.stuck_since.get_or_insert_with(Instant::now);
                if !pl.stuck_said && since.elapsed() >= Duration::from_secs(20) {
                    pl.stuck_said = true;
                    emit(Evt::Log(crate::i18n::tr("The plotter has taken nothing for 20 s: check the flow control and the cable.").into()));
                }
                return true;
            }
            let (k, last) = pl.bytes_of;
            finished(k, last, done);
            pl.bytes_of = (Kind::Raw, true);
        }
        // The EBB gets one command at a time.
        if !pl.waiting.is_empty() {
            return true;
        }
        // A stop goes out even while held.
        let raw_first = pl.out.front().is_some_and(|(_, k, _)| *k == Kind::Raw);
        if pl.hold && !raw_first {
            return true;
        }
        if pl.out.is_empty() {
            let Some((l, kind)) = queue.front() else { return true };
            let kind = *kind;
            let photo_stop = kind == Kind::Job && !*held && photo.stops_before_next();
            if kind == Kind::Wait || photo_stop {
                // Everything before has gone out and, on an EBB, its motors stand.
                if pl.is_ebb() && pl.still != Some(true) {
                    if pl.asked_at.is_none_or(|t| t.elapsed() >= Duration::from_millis(50)) {
                        pl.asked_at = Some(Instant::now());
                        pl.still = None;
                        emit(Evt::Traffic(ConsoleLine { dir: Dir::Tx, text: "QM".into(), poll: true }));
                        if p.write_all(b"QM\r").is_err() {
                            return false;
                        }
                        pl.waiting.push_back((Kind::Poll, true));
                    }
                    return true;
                }
                pl.still = None;
                pl.asked_at = None;
                if kind == Kind::Wait {
                    queue.pop_front();
                    emit(Evt::PhotoReady);
                    continue;
                }
                photo.armed = false;
                photo.held = true;
                photo.last = Some(photo.sent);
                emit(Evt::PhotoStop { line: photo.sent });
                return true;
            }
            if (*held || photo.held) && kind == Kind::Job {
                return true;
            }
            if barriers && kind == Kind::Job && base_core::resume::is_pause(l) {
                // Stop here once everything before has gone out and, on an EBB, its motors stand; then tell the program.
                if pl.is_ebb() && pl.still != Some(true) {
                    if pl.asked_at.is_none_or(|t| t.elapsed() >= Duration::from_millis(50)) {
                        pl.asked_at = Some(Instant::now());
                        pl.still = None;
                        emit(Evt::Traffic(ConsoleLine { dir: Dir::Tx, text: "QM".into(), poll: true }));
                        if p.write_all(b"QM\r").is_err() {
                            return false;
                        }
                        pl.waiting.push_back((Kind::Poll, true));
                    }
                    return true;
                }
                pl.still = None;
                pl.asked_at = None;
                let (text, _) = queue.pop_front().unwrap();
                photo.sent += 1;
                emit(Evt::Log(text.clone()));
                emit(Evt::Barrier { text, line: *done });
                *done += 1;
                emit(Evt::Progress { done: *done, total });
                *held = true;
                return true;
            }
            let (l, kind) = queue.pop_front().unwrap();
            if kind == Kind::Job {
                photo.sent += 1;
            }
            let cmds = pl.tr.translate(&l);
            if cmds.is_empty() {
                // Nothing for the plotter in this line (a comment, `$X`, `G21`…): it is done.
                finished(kind, true, done);
                continue;
            }
            let n = cmds.len();
            pl.out.extend(cmds.into_iter().enumerate().map(|(i, c)| (c, kind, i + 1 == n)));
        }
        let Some((cmd, kind, last)) = pl.out.pop_front() else { return true };
        emit(traffic(cmd.clone()));
        if pl.is_ebb() {
            if p.write_all(format!("{cmd}\r").as_bytes()).is_err() {
                return false;
            }
            pl.waiting.push_back((kind, last));
        } else {
            pl.bytes = cmd.into_bytes();
            pl.at = 0;
            pl.bytes_of = (kind, last);
        }
    }
}

fn worker(rx: Receiver<Cmd>, tx: Sender<Evt>, ctx: egui::Context, stall_after: Duration) {
    let emit = |e: Evt| {
        let _ = tx.send(e);
        ctx.request_repaint();
    };
    let traffic = |dir: Dir, text: String, poll: bool| Evt::Traffic(ConsoleLine { dir, text, poll });
    let mut port: Option<Box<dyn Link>> = None;
    let mut is_tcp = false;
    let mut controller = Controller::Grbl;
    let mut queue: VecDeque<(String, Kind)> = VecDeque::new();
    let mut pending: VecDeque<(usize, Kind)> = VecDeque::new();
    let mut inbuf = Vec::<u8>::new();
    let (mut total, mut done) = (0usize, 0usize);
    let mut last_poll = Instant::now();
    // Set after a soft reset: GRBL drops everything it receives until it has restarted and printed its banner
    // (`Grbl 1.1h ['$' for help]`), so queued lines are held back until then.
    let mut restarting: Option<Instant> = None;
    // Set with `restarting` after opening a USB port: the soft reset still to send when no banner comes (`BOOT_WAIT`).
    let mut boot_reset: Option<u8> = None;
    let mut simple = false;
    // Since when a line has been waiting for its `ok`, and the machine state from the last status report.
    let mut waiting_since: Option<Instant> = None;
    let mut stall_reported = false;
    let mut machine_state = String::new();
    let mut barriers = false;
    let mut held = false;
    let mut photo = PhotoHold::default();
    // When the last line in flight was answered, and when the last status report came: the machine stands still only when
    // a report after that says Idle.
    let mut emptied_at = Instant::now();
    let mut status_at = Instant::now();
    let mut plot_setup: Option<base_core::plotter::Setup> = None;
    let mut plot: Option<Plot> = None;
    // Held while a job is sent: the computer does not go to sleep in the middle of it.
    let mut awake: Option<crate::keep_awake::KeepAwake> = None;
    loop {
        loop {
            match rx.try_recv() {
                Ok(Cmd::Plotter(s)) => plot_setup = Some(s),
                Ok(Cmd::Connect { target, controller: c, streaming }) => {
                    let label = target.label();
                    let setup = c.plotter_language().map(|lang| match &plot_setup {
                        Some(s) => base_core::plotter::Setup { language: lang, ..s.clone() },
                        None => base_core::plotter::Setup::new(lang),
                    });
                    // Only an HPGL plotter needs the flow control of the port; a USB board (GRBL, the EBB) has none.
                    let flow = match &setup {
                        Some(s) if s.language == base_core::plotter::Language::Hpgl => s.settings.flow,
                        _ => base_core::plotter::FlowControl::None,
                    };
                    match open_link(&target, flow) {
                        Ok((mut p, tcp)) => {
                            plot = setup.map(Plot::new);
                            is_tcp = tcp;
                            controller = c;
                            simple = streaming == base_core::machine::Streaming::Simple;
                            waiting_since = None;
                            stall_reported = false;
                            restarting = None;
                            boot_reset = None;
                            match on_connect_plan(c, tcp) {
                                OnConnect::Nothing => {}
                                OnConnect::ResetNow(b) => {
                                    let _ = p.write_all(&[b]);
                                    restarting = Some(Instant::now());
                                }
                                OnConnect::WaitForBoot(b) => {
                                    boot_reset = Some(b);
                                    restarting = Some(Instant::now());
                                }
                            }
                            port = Some(p);
                            queue.clear();
                            pending.clear();
                            emit(Evt::Log(crate::i18n::trf("Connected to {}", &[&label])));
                            emit(Evt::Connected(true));
                        }
                        Err(e) => emit(Evt::Log(crate::i18n::trf("Cannot open {}: {}", &[&label, &e]))),
                    }
                }
                Ok(Cmd::Disconnect) => {
                    port = None;
                    plot = None;
                    queue.clear();
                    pending.clear();
                    held = false;
                    photo = PhotoHold::default();
                    emit(Evt::Connected(false));
                    emit(Evt::Log(crate::i18n::tr("Disconnected").into()));
                }
                Ok(Cmd::Barriers(b)) => barriers = b,
                Ok(Cmd::Continue) => held = false,
                Ok(Cmd::PhotoStops(s)) => photo.stops = s,
                Ok(Cmd::PhotoArm(a)) => photo.armed = a,
                Ok(Cmd::PhotoContinue) => photo.held = false,
                Ok(Cmd::PhotoWait) => {
                    let at = queue.iter().position(|(_, k)| *k == Kind::Job).unwrap_or(queue.len());
                    queue.insert(at, (String::new(), Kind::Wait));
                }
                Ok(Cmd::PlotterPark) => {
                    if let Some(pl) = plot.as_mut() {
                        let cmds = pl.tr.park();
                        pl.out.extend(cmds.into_iter().map(|c| (c, Kind::Raw, true)));
                    }
                }
                Ok(Cmd::Line(l)) => {
                    // Immediate lines go ahead of job lines.
                    let at = queue.iter().position(|(_, k)| *k == Kind::Job).unwrap_or(queue.len());
                    queue.insert(at, (l, Kind::Immediate));
                }
                Ok(Cmd::Job(lines)) => {
                    total = lines.len();
                    done = 0;
                    photo = PhotoHold::default();
                    queue.extend(lines.into_iter().map(|l| (l, Kind::Job)));
                    emit(Evt::Progress { done, total });
                }
                Ok(Cmd::Realtime(b)) if plot.is_some() => {
                    // A plotter has no real-time bytes: the link holds the sending itself.
                    let pl = plot.as_mut().unwrap();
                    match b {
                        b'!' => pl.hold = true,
                        b'~' => pl.hold = false,
                        _ => {}
                    }
                }
                Ok(Cmd::Realtime(b)) => {
                    if let Some(p) = port.as_mut() {
                        let _ = p.write_all(&[b]);
                        emit(traffic(Dir::Tx, realtime_name(b), false));
                    }
                }
                Ok(Cmd::Abort) => {
                    queue.clear();
                    pending.clear();
                    held = false;
                    photo = PhotoHold::default();
                    total = 0;
                    if let Some(pl) = plot.as_mut().filter(|_| port.is_some()) {
                        pl.abort();
                    } else if let Some(p) = port.as_mut() {
                        if let Some(b) = controller.abort_byte() {
                            let _ = p.write_all(&[b]);
                            emit(traffic(Dir::Tx, realtime_name(b), false));
                            restarting = Some(Instant::now());
                        }
                        if let Some(l) = controller.abort_line() {
                            queue.push_back((l.to_string(), Kind::Immediate));
                        }
                    }
                    emit(Evt::Progress { done: 0, total: 0 });
                    emit(Evt::Log(crate::i18n::tr("Aborted (soft reset)").into()));
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        let mut lost = false;
        // What the system said about it, for the console.
        let mut why = String::new();
        if let Some(p) = port.as_mut() {
            // Read
            let mut buf = [0u8; 256];
            match p.read(&mut buf) {
                Ok(n) if n > 0 => inbuf.extend_from_slice(&buf[..n]),
                // A TCP peer that closed the socket reads as zero bytes.
                Ok(_) if is_tcp => lost = true,
                Err(e) if !matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted) => {
                    lost = true;
                    why = e.to_string();
                }
                _ => {}
            }
            while let Some(i) = inbuf.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = inbuf.drain(..=i).collect();
                let line = String::from_utf8_lossy(&line).trim().to_string();
                if line.is_empty() {
                    continue;
                }
                if let Some(pl) = plot.as_mut() {
                    let answered = pl.answer(&line);
                    if answered.is_some() && line.starts_with('!') {
                        emit(Evt::Log(crate::i18n::trf("The plotter did not take a command: {}", &[&line])));
                    }
                    emit(traffic(Dir::Rx, line, answered == Some((Kind::Poll, true))));
                    if answered == Some((Kind::Job, true)) {
                        done += 1;
                        emit(Evt::Progress { done, total });
                    }
                    continue;
                }
                if restarting.is_some() && is_banner(&line) {
                    // Restarted: anything sent before the reset is gone, and so are its acknowledgements.
                    restarting = None;
                    boot_reset = None;
                    pending.clear();
                    emit(traffic(Dir::Rx, line, false));
                } else if let Some((state, x, y)) = base_core::machine::parse_status(&line) {
                    emit(traffic(Dir::Rx, line.clone(), true));
                    machine_state = state.clone();
                    status_at = Instant::now();
                    emit(Evt::Status { state, x, y, z: base_core::machine::parse_status_z(&line).unwrap_or(f64::NAN) });
                    let report = if controller == Controller::GrblOld { base_core::grbl_status::parse_legacy(&line) } else { base_core::grbl_status::parse(&line) };
                    if let Some(r) = report {
                        emit(Evt::Report(r));
                    }
                } else if restarting.is_some() && (line == "ok" || line.starts_with("error")) {
                    // Start-up noise (e.g. `error:7` from an empty EEPROM) or a late reply to a line sent before the
                    // reset: not the acknowledgement of anything queued now.
                    emit(traffic(Dir::Rx, line, false));
                } else if line == "ok" || line.starts_with("error") {
                    let kind = pending.pop_front().map(|(_, k)| k);
                    if pending.is_empty() {
                        emptied_at = Instant::now();
                    }
                    waiting_since = (!pending.is_empty()).then(Instant::now);
                    stall_reported = false;
                    emit(traffic(Dir::Rx, line.clone(), kind == Some(Kind::Poll)));
                    if kind == Some(Kind::Job) {
                        done += 1;
                        emit(Evt::Progress { done, total });
                    }
                } else {
                    emit(traffic(Dir::Rx, line, false));
                }
            }
            if let Some(b) = boot_reset.filter(|_| restarting.is_some_and(|t| t.elapsed() > BOOT_WAIT)) {
                // Opening the port did not restart the board (native USB, a board without the auto-reset): restart it now.
                boot_reset = None;
                let _ = p.write_all(&[b]);
                emit(traffic(Dir::Tx, realtime_name(b), false));
                restarting = Some(Instant::now());
            } else if boot_reset.is_none() && restarting.is_some_and(|t| t.elapsed() > BANNER_TIMEOUT) {
                // No banner (a clone that does not print one?): stream anyway rather than hang.
                restarting = None;
                pending.clear();
            }
            if let Some(pl) = plot.as_mut() {
                if !plot_send(pl, p.as_mut(), &mut queue, &mut held, &mut photo, barriers, &mut done, total, &emit) {
                    lost = true;
                }
                // The state and the position as the plotter would report them, when they changed.
                // A job that waits at a pause leaves the plotter standing.
                let queued = queue.iter().any(|(_, k)| *k != Kind::Wait && !((held || photo.held) && *k == Kind::Job));
                let state = if pl.hold { "Hold" } else if pl.busy() || queued { "Run" } else { "Idle" };
                let (w, m, down) = (pl.tr.work_position(), pl.tr.machine_position(), pl.tr.pen_is_down());
                if pl.shown.as_ref() != Some(&(state.to_string(), w, down)) {
                    pl.shown = Some((state.to_string(), w, down));
                    emit(Evt::Status { state: state.to_string(), x: w[0], y: w[1], z: f64::NAN });
                    emit(Evt::Report(base_core::grbl_status::Report { state: state.to_string(), mpos: Some([m[0], m[1], 0.0]), wpos: Some([w[0], w[1], 0.0]), pen_down: Some(down), ..Default::default() }));
                }
            }
            // Write while the controller's RX buffer has room.
            while let Some((l, front_kind)) = queue.front().filter(|_| restarting.is_none() && plot.is_none()) {
                let front_kind = *front_kind;
                let still = machine_state.split(':').next().unwrap_or("") == "Idle" && status_at > emptied_at && pending.is_empty();
                if front_kind == Kind::Wait {
                    if !still {
                        break;
                    }
                    queue.pop_front();
                    emit(Evt::PhotoReady);
                    continue;
                }
                // A job that stopped at a pause sends nothing more of itself; immediate lines still go.
                if (held || photo.held) && front_kind == Kind::Job {
                    break;
                }
                if front_kind == Kind::Job && photo.stops_before_next() {
                    // Everything before is done and a report after it says the machine stands still: stop here.
                    if !still {
                        break;
                    }
                    photo.armed = false;
                    photo.held = true;
                    photo.last = Some(photo.sent);
                    emit(Evt::PhotoStop { line: photo.sent });
                    break;
                }
                if barriers && front_kind == Kind::Job && base_core::resume::is_pause(l) {
                    // Wait until everything before it has been done, then stop here and tell the program.
                    let idle = machine_state.split(':').next().unwrap_or("") == "Idle";
                    if !pending.is_empty() || !idle {
                        break;
                    }
                    let (text, _) = queue.pop_front().unwrap();
                    photo.sent += 1;
                    emit(Evt::Log(text.clone()));
                    emit(Evt::Barrier { text, line: done });
                    done += 1;
                    emit(Evt::Progress { done, total });
                    held = true;
                    break;
                }
                let used: usize = pending.iter().map(|(n, _)| n).sum();
                // GRBL takes every byte above 127 for a command of its own, even inside a comment (0x84 opens the safety
                // door, 0x9B lowers the spindle...): only ASCII goes out, the letters of other languages without their marks.
                let len = base_core::gcode_out::ascii(l).len();
                // Simple streaming keeps one line in flight; counting fills the controller's buffer. A line longer than the
                // buffer goes alone when nothing waits (the controller answers it with an error instead of the job hanging).
                if (used + len + 1 > RX_BUFFER && !pending.is_empty()) || (simple && !pending.is_empty()) {
                    break;
                }
                let (l, kind) = queue.pop_front().unwrap();
                if kind == Kind::Job {
                    photo.sent += 1;
                }
                let l = base_core::gcode_out::ascii(&l);
                emit(traffic(Dir::Tx, l.clone(), kind == Kind::Poll));
                if let Err(e) = p.write_all(format!("{l}\n").as_bytes()) {
                    lost = true;
                    why = e.to_string();
                    break;
                }
                if pending.is_empty() {
                    waiting_since = Some(Instant::now());
                }
                pending.push_back((l.len() + 1, kind));
                // `$C` out of check mode restarts GRBL, as a soft reset does: what follows at once would be thrown away.
                if l == "$C" && machine_state.split(':').next().unwrap_or("") == "Check" {
                    restarting = Some(Instant::now());
                    break;
                }
            }
            // A job that waits for an answer while the machine stands still: say so, ask for the state, and leave the
            // decision to the user (nothing is resumed or sent on its own).
            let moving = plot.is_some() || matches!(machine_state.split(':').next().unwrap_or(""), "Run" | "Hold" | "Home" | "Jog" | "Door" | "Check" | "Tool");
            let running_job = total > 0 && done < total;
            if let (Some(t), true) = (waiting_since, running_job && !pending.is_empty() && !moving && !stall_reported) {
                if t.elapsed() >= stall_after {
                    stall_reported = true;
                    let secs = t.elapsed().as_secs();
                    emit(Evt::Log(crate::i18n::trf("No answer from the controller for {} s while a job is running (state: {}).", &[&secs, &machine_state])));
                    emit(Evt::Stalled { secs, state: machine_state.clone() });
                    if let StatusPoll::Byte(b) = controller.status_poll() {
                        let _ = p.write_all(&[b]);
                        emit(traffic(Dir::Tx, (b as char).to_string(), true));
                    }
                }
            }
            // No status requests while the controller restarts: a `?` during the bootloader of an Arduino Mega keeps GRBL
            // from starting.
            if plot.is_none() && restarting.is_none() && last_poll.elapsed() > Duration::from_millis(controller.poll_interval_ms()) {
                last_poll = Instant::now();
                match controller.status_poll() {
                    StatusPoll::Byte(b) => {
                        let _ = p.write_all(&[b]);
                        emit(traffic(Dir::Tx, (b as char).to_string(), true));
                    }
                    // Line-based polling only when nothing else is waiting, so jobs are not slowed down.
                    StatusPoll::Line(l) if queue.is_empty() && pending.is_empty() => queue.push_back((l.to_string(), Kind::Poll)),
                    _ => {}
                }
            }
        }
        if lost {
            port = None;
            plot = None;
            queue.clear();
            pending.clear();
            photo = PhotoHold::default();
            emit(Evt::Connected(false));
            let msg = crate::i18n::tr("Connection lost");
            emit(Evt::Log(if why.is_empty() { msg.into() } else { format!("{msg}: {why}") }));
        }
        let works = plot.as_ref().is_some_and(|pl| pl.busy()) || matches!(machine_state.split(':').next().unwrap_or(""), "Run" | "Hold");
        let left = queue.iter().any(|(_, k)| *k == Kind::Job) || pending.iter().any(|(_, k)| *k == Kind::Job);
        match (crate::keep_awake::needed(port.is_some(), left, awake.is_some(), works), &awake) {
            (true, None) => awake = Some(crate::keep_awake::KeepAwake::start("A job is being sent to the machine")),
            (false, Some(_)) => awake = None,
            _ => {}
        }
        std::thread::sleep(Duration::from_millis(if port.is_some() { 2 } else { 30 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// A port as Windows has it: a write that needs longer than the limit fails, or ends with nothing taken.
    struct SlowPort {
        limit: Duration,
        needs: Duration,
        fails: bool,
        got: Vec<u8>,
    }
    impl Read for SlowPort {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::TimedOut.into())
        }
    }
    impl Write for SlowPort {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if self.needs > self.limit {
                return if self.fails { Err(std::io::ErrorKind::TimedOut.into()) } else { Ok(0) };
            }
            // Takes a line in pieces.
            let n = buf.len().min(4);
            self.got.extend_from_slice(&buf[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl TimeLimit for SlowPort {
        fn limit(&mut self, d: Duration) -> std::io::Result<()> {
            self.limit = d;
            Ok(())
        }
    }

    #[test]
    fn a_slow_write_to_a_serial_port_is_not_a_lost_connection() {
        for fails in [true, false] {
            let slow = |needs| SerialLink(SlowPort { limit: READ_WAIT, needs, fails, got: vec![] });
            // Longer than a read waits: the line goes out whole and once, and reads are short again afterwards.
            let mut p = slow(Duration::from_millis(40));
            p.write_all(b"G4 P0.15\n").unwrap();
            assert_eq!(p.0.got, b"G4 P0.15\n");
            assert_eq!(p.0.limit, READ_WAIT);
            // `write` is not made to wait (a plotter whose buffer is full).
            assert!(!matches!(p.write(b"M3 S0\n"), Ok(n) if n > 0));
            // A port that takes nothing at all is lost.
            let mut dead = slow(WRITE_WAIT * 2);
            assert_eq!(dead.write_all(b"M3 S0\n").unwrap_err().kind(), std::io::ErrorKind::TimedOut);
            assert_eq!(dead.0.limit, READ_WAIT);
        }
    }

    fn info(name: &str, usb: Option<(u16, u16)>) -> PortInfo {
        PortInfo { name: name.into(), usb }
    }

    #[test]
    fn the_layers_of_a_job_are_found_in_the_lines_and_in_the_text_with_the_same_numbers() {
        let text = "(MillCreator: t)\nG21 G90\n(Layer: cut)\nG0 X1\nG1 X2\n(Layer: pocket)\nG0 X3\n; comment\n(Layer: engrave)\nG1 X4\nM30\n";
        let lines = clean_gcode(text);
        let from_lines = layer_marks(&lines);
        assert_eq!(from_lines.len(), 2, "the first layer is not a mark: {from_lines:?}");
        assert_eq!(lines[from_lines[0]], "(Layer: pocket)");
        assert_eq!(layer_marks_in_text(text), from_lines);
        // A laser job: `; layer` comments are gone from the lines, the numbers still point at the first line of the next layer.
        let laser = "; job\nG21\n; layer Cut (line) speed 20\nG1 X1\nG1 X2\n; pass 2/2\nG1 X3\n; layer Fill (fill) speed 90\nG1 Y1\nM5\n";
        let marks = layer_marks_in_text(laser);
        assert_eq!(marks.len(), 1);
        assert_eq!(clean_gcode(laser)[marks[0]], "G1 Y1");
        assert!(layer_marks(&[]).is_empty() && layer_marks_in_text("G0 X1\n").is_empty());
        // Comments written with a semicolon: the layers and the words of a stop are kept for the sending, in brackets.
        let semi = "; MillCreator: t\nG21 G90 ; units\n; Layer: cut (Line) speed 20 mm/s\nG0 X1\nM0 ; Change the bit to: V-bit (60)\n; Layer: pocket\nG1 X2\nM0\n";
        let lines = clean_gcode(semi);
        assert_eq!(lines, ["G21 G90", "(Layer: cut  Line  speed 20 mm/s)", "G0 X1", "M0 (Change the bit to: V-bit  60)", "(Layer: pocket)", "G1 X2", "M0"]);
        assert_eq!(layer_marks(&lines), vec![4]);
    }

    #[test]
    fn ports_are_found_by_usb_id_when_their_names_change() {
        let ports = vec![info("/dev/ttyUSB1", Some((0x1a86, 0x7523))), info("/dev/ttyACM0", Some((0x0403, 0x6001))), info("/dev/ttyS0", None)];
        // The port field may itself be a VID:PID.
        assert_eq!(resolve_port("0403:6001", "", &ports), "/dev/ttyACM0");
        assert_eq!(resolve_port("1A86:7523", "", &ports), "/dev/ttyUSB1");
        // A bound profile whose old name is gone (or now belongs to another device) follows the ids.
        assert_eq!(resolve_port("/dev/ttyUSB0", "1a86:7523", &ports), "/dev/ttyUSB1");
        assert_eq!(resolve_port("/dev/ttyACM0", "1a86:7523", &ports), "/dev/ttyUSB1");
        // While the name still has the right ids it stays.
        assert_eq!(resolve_port("/dev/ttyUSB1", "1a86:7523", &ports), "/dev/ttyUSB1");
        // Without a binding the name is used as it is, also when it is not there.
        assert_eq!(resolve_port("/dev/ttyUSB9", "", &ports), "/dev/ttyUSB9");
        assert_eq!(resolve_port("0403:9999", "", &ports), "0403:9999");
        // Nonsense ids are not ids.
        assert_eq!(base_core::machine::parse_usb_id("zz:12"), None);
        assert_eq!(base_core::machine::parse_usb_id("12345:1"), None);
        assert_eq!(base_core::machine::parse_usb_id("0403:6001"), Some((0x0403, 0x6001)));
        assert_eq!(info("COM3", Some((0x1a86, 0x7523))).label(), "COM3 (1a86:7523)");
    }

    /// A stand-in for `ser2net` + GRBL: answers every line with `ok`, every `?` with a status report and a soft reset
    /// with the start-up banner.
    fn fake_grbl(listener: TcpListener, close_after_ms: u64) {
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(20)));
            let start = Instant::now();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 64];
            while start.elapsed() < Duration::from_millis(close_after_ms) {
                if let Ok(n) = s.read(&mut chunk) {
                    for &b in &chunk[..n] {
                        match b {
                            b'?' => {
                                let _ = s.write_all(b"<Idle|MPos:1.000,2.000,0.000|FS:0,0>\n");
                            }
                            b'\n' => {
                                buf.clear();
                                let _ = s.write_all(b"ok\n");
                            }
                            0x18 => {
                                // Like GRBL after a soft reset.
                                buf.clear();
                                let _ = s.write_all(b"\r\nGrbl 1.1h ['$' for help]\r\n");
                            }
                            _ => buf.push(b),
                        }
                    }
                }
            }
            // Dropping the socket closes the connection.
        });
    }

    fn wait_for(link: &LaserLink, secs: f32, mut pred: impl FnMut(&Evt) -> bool) -> bool {
        let t = Instant::now();
        while t.elapsed().as_secs_f32() < secs {
            for e in link.poll() {
                if pred(&e) {
                    return true;
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    #[test]
    fn streams_gcode_over_tcp_like_ser2net() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        fake_grbl(listener, 1500);
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))), "connected");
        link.send(Cmd::Job(vec!["G21".into(), "G0 X5 Y5".into(), "M5".into()]));
        let mut done = false;
        assert!(wait_for(&link, 3.0, |e| {
            if let Evt::Progress { done: d, total } = e {
                done = *d == 3 && *total == 3;
            }
            done
        }), "three lines acknowledged");
        // A status report from the poll arrives too.
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Status { x, y, .. } if (*x - 1.0).abs() < 1e-9 && (*y - 2.0).abs() < 1e-9)), "status");
        // The server closes the socket: the link reports the loss.
        assert!(wait_for(&link, 4.0, |e| matches!(e, Evt::Connected(false))), "connection lost detected");
    }

    /// A controller that acknowledges lines slowly (or not at all) and reports how many lines it had in flight.
    fn slow_grbl(listener: TcpListener, ack_delay_ms: u64, silent_from: Option<usize>, state: &'static str) -> std::sync::mpsc::Receiver<usize> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(10)));
            let start = Instant::now();
            let (mut buf, mut chunk) = (Vec::<u8>::new(), [0u8; 64]);
            let (mut inflight, mut seen, mut max) = (0usize, 0usize, 0usize);
            let mut ack_at: Option<Instant> = None;
            while start.elapsed() < Duration::from_secs(6) {
                let read = s.read(&mut chunk);
                // The worker closed the socket: done.
                if matches!(read, Ok(0)) {
                    break;
                }
                if let Ok(n) = read {
                    for &b in &chunk[..n] {
                        match b {
                            b'?' => {
                                let _ = s.write_all(format!("<{state}|MPos:0.000,0.000,0.000|FS:0,0>\n").as_bytes());
                            }
                            0x18 => {
                                let _ = s.write_all(b"\r\nGrbl 1.1h ['$' for help]\r\n");
                            }
                            b'\n' => {
                                buf.clear();
                                seen += 1;
                                inflight += 1;
                                max = max.max(inflight);
                                if ack_at.is_none() {
                                    ack_at = Some(Instant::now() + Duration::from_millis(ack_delay_ms));
                                }
                            }
                            _ => buf.push(b),
                        }
                    }
                }
                // Acknowledge the oldest line when its time has come, unless the controller has gone quiet.
                if inflight > 0 && ack_at.is_some_and(|t| Instant::now() >= t) && silent_from.map_or(true, |n| seen <= n) {
                    inflight -= 1;
                    let _ = s.write_all(b"ok\n");
                    ack_at = (inflight > 0).then(|| Instant::now() + Duration::from_millis(ack_delay_ms));
                }
            }
            let _ = tx.send(max);
        });
        rx
    }

    fn run_job_on(streaming: base_core::machine::Streaming, lines: usize, ack_ms: u64) -> usize {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let max = slow_grbl(listener, ack_ms, None, "Idle");
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link.send(Cmd::Job((0..lines).map(|i| format!("G1 X{i}")).collect()));
        let mut finished = false;
        assert!(wait_for(&link, 6.0, |e| {
            if let Evt::Progress { done, total } = e {
                finished = *done == lines && *total == lines;
            }
            finished
        }), "the job finishes");
        link.send(Cmd::Disconnect);
        max.recv_timeout(Duration::from_secs(8)).unwrap()
    }

    #[test]
    fn only_ascii_is_sent_and_a_line_longer_than_the_buffer_does_not_hang_the_job() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let _max = slow_grbl(listener, 5, None, "Idle");
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        let long = format!("({})", "x".repeat(200));
        link.send(Cmd::Job(vec!["G1 X1".into(), "(Layer: Kieszeń ąś)".into(), long, "G1 X2".into()]));
        let (mut sent, mut finished) = (vec![], false);
        assert!(wait_for(&link, 4.0, |e| {
            match e {
                Evt::Traffic(ConsoleLine { dir: Dir::Tx, text, poll: false }) => sent.push(text.clone()),
                Evt::Progress { done, total } => finished = *done == 4 && *total == 4,
                _ => {}
            }
            finished
        }), "the job finishes: {sent:?}");
        assert!(sent.contains(&"(Layer: Kieszen as)".to_string()), "{sent:?}");
        assert!(sent.iter().all(|l| l.is_ascii()), "{sent:?}");
        link.send(Cmd::Disconnect);
    }

    #[test]
    fn counting_keeps_several_lines_in_flight_and_simple_keeps_one() {
        assert!(run_job_on(base_core::machine::Streaming::Counting, 6, 40) > 1, "counting fills the buffer");
        assert_eq!(run_job_on(base_core::machine::Streaming::Simple, 6, 40), 1, "simple waits for every ok");
    }

    #[test]
    fn a_job_that_waits_with_the_machine_standing_still_is_reported_once() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let _max = slow_grbl(listener, 5, Some(2), "Idle");
        let link = LaserLink::spawn_with(egui::Context::default(), Duration::from_millis(400));
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        // The third and later lines are never acknowledged.
        link.send(Cmd::Job((0..6).map(|i| format!("G1 X{i}")).collect()));
        let mut stalled = 0;
        let mut state = String::new();
        wait_for(&link, 3.0, |e| {
            if let Evt::Stalled { state: s, .. } = e {
                stalled += 1;
                state = s.clone();
            }
            false
        });
        assert_eq!(stalled, 1, "reported exactly once");
        assert_eq!(state, "Idle");
    }

    #[test]
    fn a_machine_that_is_moving_is_not_called_stalled() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let _max = slow_grbl(listener, 5, Some(2), "Run");
        let link = LaserLink::spawn_with(egui::Context::default(), Duration::from_millis(400));
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link.send(Cmd::Job((0..6).map(|i| format!("G1 X{i}")).collect()));
        assert!(!wait_for(&link, 2.0, |e| matches!(e, Evt::Stalled { .. })));
    }

    #[test]
    fn a_job_stops_at_a_pause_lets_immediate_lines_through_and_goes_on_when_told() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        fake_grbl(listener, 4000);
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link.send(Cmd::Barriers(true));
        link.send(Cmd::Job(vec!["G0 X1".into(), "M0 (Change the bit to: V-bit)".into(), "G0 X2".into(), "G0 X3".into()]));
        let mut barrier = None;
        assert!(wait_for(&link, 3.0, |e| {
            if let Evt::Barrier { text, line } = e {
                barrier = Some((text.clone(), *line));
            }
            barrier.is_some()
        }), "the job stops at M0");
        assert_eq!(barrier, Some(("M0 (Change the bit to: V-bit)".to_string(), 1)));
        // While it waits, an immediate line is answered and the job does not move on.
        link.send(Cmd::Line("G10 L20 P1 Z0".into()));
        let mut oks_after = 0;
        let mut progressed = false;
        wait_for(&link, 1.0, |e| {
            match e {
                Evt::Traffic(l) if l.dir == Dir::Tx && l.text == "G10 L20 P1 Z0" => oks_after += 1,
                Evt::Progress { done, .. } if *done > 2 => progressed = true,
                _ => {}
            }
            false
        });
        assert_eq!(oks_after, 1, "the immediate line was sent");
        assert!(!progressed, "the job waits");
        // The system lists what keeps it awake: this program, also while the job waits.
        #[cfg(target_os = "macos")]
        let awake = || {
            let out = std::process::Command::new("pmset").args(["-g", "assertions"]).output().unwrap().stdout;
            let me = format!("pid {}(", std::process::id());
            String::from_utf8_lossy(&out).lines().any(|l| l.contains(&me) && l.contains("A job is being sent"))
        };
        #[cfg(target_os = "macos")]
        assert!(awake(), "the computer stays awake");
        link.send(Cmd::Continue);
        let mut finished = false;
        assert!(wait_for(&link, 3.0, |e| {
            if let Evt::Progress { done, total } = e {
                finished = *done == 4 && *total == 4;
            }
            finished
        }), "the job goes on after Continue");
        // (Other tests send jobs too: wait until none does.)
        #[cfg(target_os = "macos")]
        assert!((0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(200));
            !awake()
        }), "and may sleep again");
    }

    #[test]
    fn an_armed_job_stops_for_a_photo_at_its_next_stop_point_waits_for_the_trip_and_goes_on() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        fake_grbl(listener, 5000);
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        let job: Vec<String> = (0..6).map(|i| format!("G1 X{i} F100")).collect();
        link.send(Cmd::Job(job));
        // It may stop before lines 2 and 4; armed, it stops at the first of them it has not passed.
        link.send(Cmd::PhotoStops(vec![false, false, true, false, true, false]));
        link.send(Cmd::PhotoArm(true));
        let mut stop = None;
        assert!(wait_for(&link, 3.0, |e| {
            if let Evt::PhotoStop { line } = e {
                stop = Some(*line);
            }
            stop.is_some()
        }), "the job stops for the photo");
        assert_eq!(stop, Some(2));
        // The trip: lines go out while the job waits, and the link says when the machine stands still after them.
        link.send(Cmd::Line("G53 G0 X0 Y0".into()));
        link.send(Cmd::PhotoWait);
        let (mut sent_trip, mut job_moved) = (false, false);
        assert!(wait_for(&link, 3.0, |e| {
            match e {
                Evt::Traffic(l) if l.dir == Dir::Tx && l.text == "G53 G0 X0 Y0" => sent_trip = true,
                Evt::Traffic(l) if l.dir == Dir::Tx && l.text == "G1 X2 F100" => job_moved = true,
                _ => {}
            }
            matches!(e, Evt::PhotoReady)
        }));
        assert!(sent_trip && !job_moved, "the trip went out, the job waited");
        // Armed again at once: not before the same line a second time, but at the next stop point.
        link.send(Cmd::PhotoContinue);
        link.send(Cmd::PhotoArm(true));
        let mut next = None;
        assert!(wait_for(&link, 3.0, |e| {
            if let Evt::PhotoStop { line } = e {
                next = Some(*line);
            }
            next.is_some()
        }));
        assert_eq!(next, Some(4));
        // Not armed again: no more stops.
        link.send(Cmd::PhotoContinue);
        let mut again = false;
        assert!(wait_for(&link, 3.0, |e| {
            again |= matches!(e, Evt::PhotoStop { .. });
            matches!(e, Evt::Progress { done: 6, total: 6 })
        }));
        assert!(!again);
    }

    #[test]
    fn an_hpgl_plotter_stops_for_a_photo_goes_aside_with_its_own_commands_and_comes_back() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(10)));
            let (mut all, mut chunk, start) = (Vec::new(), [0u8; 256], Instant::now());
            while start.elapsed() < Duration::from_secs(4) {
                match s.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => all.extend_from_slice(&chunk[..n]),
                    Err(_) => {}
                }
            }
            let _ = tx.send(String::from_utf8_lossy(&all).to_string());
        });
        let link = LaserLink::spawn(egui::Context::default());
        let mut setup = plot_setup(base_core::plotter::Language::Hpgl);
        setup.settings.hpgl.park = "PA0,8000;".into();
        link.send(Cmd::Plotter(setup));
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Hpgl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link.send(Cmd::Job(vec!["G0 X10 Y5".into(), "G0 Z0".into(), "G1 X20 F1200".into(), "G0 Z3".into(), "G0 X30 Y5".into()]));
        link.send(Cmd::PhotoStops(vec![false, false, false, false, true]));
        link.send(Cmd::PhotoArm(true));
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::PhotoStop { line: 4 })));
        link.send(Cmd::PlotterPark);
        link.send(Cmd::PhotoWait);
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::PhotoReady)));
        link.send(Cmd::Line("G0 X20 Y5".into()));
        link.send(Cmd::PhotoContinue);
        assert!(finishes(&link, 5, 3.0));
        link.send(Cmd::Disconnect);
        assert_eq!(rx.recv_timeout(Duration::from_secs(6)).unwrap(), "IN;SP1;PU;PA400,200;PD;VS2;PA800,200;PU;PA0,8000;PA800,200;PA1200,200;");
    }

    #[test]
    fn pauses_are_sent_to_the_controller_when_barriers_are_off() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        fake_grbl(listener, 2500);
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link.send(Cmd::Job(vec!["G0 X1".into(), "M0".into(), "G0 X2".into()]));
        let mut finished = false;
        let mut barrier = false;
        assert!(wait_for(&link, 3.0, |e| {
            match e {
                Evt::Barrier { .. } => barrier = true,
                Evt::Progress { done, total } => finished = *done == 3 && *total == 3,
                _ => {}
            }
            finished
        }));
        assert!(!barrier);
    }

    /// A stand-in for an EiBotBoard: every command (ended by CR) is answered with `OK` after `delay_ms`, `QS` with a step
    /// position first, `ES` with whether it stopped something. The commands it got go back through the channel.
    fn fake_ebb(listener: TcpListener, delay_ms: u64, run_ms: u64) -> std::sync::mpsc::Receiver<Vec<String>> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(10)));
            let start = Instant::now();
            let (mut buf, mut chunk, mut got) = (Vec::<u8>::new(), [0u8; 64], Vec::<String>::new());
            while start.elapsed() < Duration::from_millis(run_ms) {
                let read = s.read(&mut chunk);
                if matches!(read, Ok(0)) {
                    break;
                }
                if let Ok(n) = read {
                    for &b in &chunk[..n] {
                        if b != b'\r' {
                            buf.push(b);
                            continue;
                        }
                        let cmd = String::from_utf8_lossy(&buf).to_string();
                        buf.clear();
                        std::thread::sleep(Duration::from_millis(delay_ms));
                        let answer = match cmd.as_str() {
                            "QS" => "123,45\r\nOK\r\n".to_string(),
                            // Moving at the first question, standing after it; this answer has no OK.
                            "QM" if !got.iter().any(|c| c == "QM") => "QM,1,1,0,1\n\r".to_string(),
                            "QM" => "QM,0,0,0,0\n\r".to_string(),
                            "ES" => "1\r\nOK\r\n".to_string(),
                            "XX" => "!8 Err: Unknown command\r\n".to_string(),
                            _ => "OK\r\n".to_string(),
                        };
                        let _ = s.write_all(answer.as_bytes());
                        got.push(cmd);
                    }
                }
            }
            let _ = tx.send(got);
        });
        rx
    }

    fn plot_setup(language: base_core::plotter::Language) -> base_core::plotter::Setup {
        base_core::plotter::Setup { language, settings: base_core::plotter::PlotterSettings { reverse_y: false, ..Default::default() }, pen: base_core::plotter::PenSense::Z { up: 3.0, down: 0.0 }, rapid: 6000.0 }
    }

    fn connect_plotter(controller: Controller, port: u16) -> LaserLink {
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Plotter(plot_setup(controller.plotter_language().unwrap())));
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link
    }

    fn finishes(link: &LaserLink, n: usize, secs: f32) -> bool {
        let mut finished = false;
        wait_for(link, secs, |e| {
            if let Evt::Progress { done, total } = e {
                finished = *done == n && *total == n;
            }
            finished
        })
    }

    #[test]
    fn an_ebb_gets_its_own_commands_one_at_a_time_and_reports_where_the_pen_is() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let got = fake_ebb(listener, 2, 2500);
        let link = connect_plotter(Controller::Ebb, port);
        link.send(Cmd::Job(vec!["G21 G90".into(), "G0 X10".into(), "G0 Z0".into(), "G1 X20 F600 (draw)".into(), "G0 Z3".into()]));
        let (mut finished, mut idle_at_20) = (false, false);
        assert!(wait_for(&link, 3.0, |e| {
            match e {
                Evt::Progress { done, total } => finished = *done == 5 && *total == 5,
                Evt::Status { state, x, .. } => idle_at_20 = state == "Idle" && (*x - 20.0).abs() < 1e-9,
                _ => {}
            }
            finished && idle_at_20
        }), "every line is acknowledged and the pen stands at X20: {finished} {idle_at_20}");
        link.send(Cmd::Disconnect);
        let got = got.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(&got[..4], ["EM,1,1", "SC,4,20641", "SC,5,15248", "SP,1"]);
        assert_eq!(&got[4..], ["SM,100,800,800", "SP,0", "SM,1000,800,800", "SP,1"]);
    }

    #[test]
    fn an_ebb_stops_at_a_pause_holds_and_a_stop_lifts_the_pen_and_finds_the_motors() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let got = fake_ebb(listener, 40, 5000);
        let link = connect_plotter(Controller::Ebb, port);
        link.send(Cmd::Barriers(true));
        link.send(Cmd::Job(vec!["G0 X1".into(), "M0 (Change the pen to: red)".into(), "G0 X2".into(), "G0 X3".into(), "G0 X4".into(), "G0 X5".into()]));
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Barrier { line: 1, .. })), "the job stops at M0 with the plotter standing");
        // Held by `!`: going on from the pause sends nothing until `~`.
        link.send(Cmd::Realtime(b'!'));
        link.send(Cmd::Continue);
        assert!(wait_for(&link, 1.0, |e| matches!(e, Evt::Status { state, .. } if state == "Hold")));
        assert!(!wait_for(&link, 0.5, |e| matches!(e, Evt::Progress { done, .. } if *done > 2)), "nothing goes out while held");
        link.send(Cmd::Realtime(b'~'));
        assert!(wait_for(&link, 2.0, |e| matches!(e, Evt::Progress { done: 3, .. })), "it goes on after ~");
        link.send(Cmd::Abort);
        // The motors are where the board says, not where the job would have got.
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Status { x, .. } if (*x - 168.0 / 160.0).abs() < 1e-9)), "the position comes from QS");
        link.send(Cmd::Disconnect);
        let got = got.recv_timeout(Duration::from_secs(8)).unwrap();
        let n = got.len();
        assert_eq!(&got[n - 3..], ["ES", "SP,1", "QS"], "{got:?}");
        // Before the pause the board was asked until its motors stood.
        let qm: Vec<usize> = got.iter().enumerate().filter(|(_, c)| *c == "QM").map(|(i, _)| i).collect();
        assert!(qm.len() >= 2 && qm[0] == 5, "asked after the first move, twice at least: {got:?}");
        assert!(!got.iter().any(|c| c.contains("SM") && c.ends_with(",400,400")), "X5 was never sent: {got:?}");
    }

    #[test]
    fn an_hpgl_plotter_gets_the_bytes_and_a_line_is_done_when_the_port_took_it() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(10)));
            let (mut all, mut chunk, start) = (Vec::new(), [0u8; 256], Instant::now());
            while start.elapsed() < Duration::from_secs(3) {
                match s.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => all.extend_from_slice(&chunk[..n]),
                    Err(_) => {}
                }
            }
            let _ = tx.send(String::from_utf8_lossy(&all).to_string());
        });
        let link = connect_plotter(Controller::Hpgl, port);
        link.send(Cmd::Job(vec!["G0 X10 Y5".into(), "G0 Z0".into(), "G1 X20 F1200".into(), "G0 Z3".into(), "$H".into()]));
        assert!(finishes(&link, 5, 3.0));
        link.send(Cmd::Disconnect);
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), "IN;SP1;PU;PA400,200;PD;VS2;PA800,200;PU;PA0,0;");
    }

    #[test]
    fn the_banner_of_grblhal_ends_the_wait_after_the_reset_at_once() {
        assert!(is_banner("GrblHAL 1.1f ['$' or '$HELP' for help]") && is_banner("Grbl 3.7 [FluidNC v3.7.8 (wifi) '$' for help]"));
        assert!(is_banner("Grbl 1.1h ['$' for help]") && !is_banner("[MSG:INFO: FluidNC]") && !is_banner("ok"));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(10)));
            let (mut chunk, start) = ([0u8; 64], Instant::now());
            while start.elapsed() < Duration::from_secs(4) {
                if let Ok(n) = s.read(&mut chunk) {
                    for &b in &chunk[..n] {
                        match b {
                            0x18 => {
                                let _ = s.write_all(b"\r\nGrblHAL 1.1f ['$' or '$HELP' for help]\r\n");
                            }
                            b'\n' => {
                                let _ = s.write_all(b"ok\n");
                            }
                            _ => {}
                        }
                    }
                }
            }
        });
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        let t = Instant::now();
        link.send(Cmd::Job(vec!["G21".into()]));
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Progress { done: 1, total: 1 })));
        assert!(t.elapsed() < BANNER_TIMEOUT / 2, "the job did not wait for the banner timeout: {:?}", t.elapsed());
    }

    #[test]
    fn a_usb_port_waits_for_the_boot_and_tcp_resets_at_once() {
        assert_eq!(on_connect_plan(Controller::Grbl, true), OnConnect::ResetNow(0x18));
        assert_eq!(on_connect_plan(Controller::Grbl, false), OnConnect::WaitForBoot(0x18));
        assert_eq!(on_connect_plan(Controller::GrblOld, false), OnConnect::WaitForBoot(0x18));
        assert_eq!(on_connect_plan(Controller::Marlin, false), OnConnect::Nothing);
        assert_eq!(on_connect_plan(Controller::Marlin, true), OnConnect::Nothing);
    }

    /// A board on a "USB port" (a socket the worker treats as one): it prints its banner `boot_ms` after the connection on
    /// its own (an Arduino that restarted when the port opened), or never if `None`; a soft reset prints it at once. Every
    /// byte received is kept with the time it came, for the test to look at.
    fn fake_usb_board(listener: TcpListener, boot_ms: Option<u64>) -> std::sync::Arc<std::sync::Mutex<Vec<(u8, Duration)>>> {
        let got = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = got.clone();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_millis(5))).unwrap();
            let (mut chunk, start, mut booted) = ([0u8; 64], Instant::now(), false);
            while start.elapsed() < Duration::from_secs(8) {
                if !booted && boot_ms.is_some_and(|ms| start.elapsed() >= Duration::from_millis(ms)) {
                    booted = true;
                    let _ = s.write_all(b"\r\nGrbl 1.1h ['$' for help]\r\n");
                }
                if let Ok(n) = s.read(&mut chunk) {
                    for &b in &chunk[..n] {
                        seen.lock().unwrap().push((b, start.elapsed()));
                        match b {
                            0x18 => {
                                booted = true;
                                let _ = s.write_all(b"\r\nGrbl 1.1h ['$' for help]\r\n");
                            }
                            b'\n' => {
                                let _ = s.write_all(b"ok\n");
                            }
                            b'?' => {
                                let _ = s.write_all(b"<Idle|MPos:0.000,0.000,0.000|FS:0,0>\n");
                            }
                            _ => {}
                        }
                    }
                }
            }
        });
        got
    }

    #[test]
    fn a_usb_board_gets_nothing_until_its_boot_banner() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let got = fake_usb_board(listener, Some(1200));
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::TcpAsUsb { port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link.send(Cmd::Job(vec!["G21".into(), "G0 X1".into()]));
        assert!(wait_for(&link, 4.0, |e| matches!(e, Evt::Progress { done: 2, total: 2 })), "the job ran after the banner");
        let got = got.lock().unwrap();
        // No soft reset, no status request and no line while the bootloader runs: a Mega would not start GRBL then.
        assert!(got.iter().all(|(_, t)| *t >= Duration::from_millis(1200)), "bytes before the banner: {:?}", got.iter().filter(|(_, t)| *t < Duration::from_millis(1200)).collect::<Vec<_>>());
        assert!(!got.iter().any(|(b, _)| *b == 0x18), "a board that restarted gets no soft reset");
    }

    #[test]
    fn a_usb_board_that_did_not_restart_gets_the_soft_reset_after_the_wait() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let got = fake_usb_board(listener, None);
        let link = LaserLink::spawn(egui::Context::default());
        link.send(Cmd::Connect { target: Target::TcpAsUsb { port }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 3.0, |e| matches!(e, Evt::Connected(true))));
        link.send(Cmd::Job(vec!["G21".into()]));
        assert!(wait_for(&link, 6.0, |e| matches!(e, Evt::Progress { done: 1, total: 1 })), "the job ran after the soft reset");
        let got = got.lock().unwrap();
        let resets: Vec<_> = got.iter().filter(|(b, _)| *b == 0x18).collect();
        assert_eq!(resets.len(), 1, "one soft reset: {resets:?}");
        assert!(resets[0].1 >= BOOT_WAIT, "the soft reset came after the wait for the boot: {:?}", resets[0].1);
        assert!(got.iter().all(|(_, t)| *t >= BOOT_WAIT), "nothing before the soft reset");
    }

    #[test]
    fn unreachable_host_reports_an_error() {
        let link = LaserLink::spawn(egui::Context::default());
        // Port 1 on localhost is closed.
        link.send(Cmd::Connect { target: Target::Tcp { host: "127.0.0.1".into(), port: 1 }, controller: Controller::Grbl, streaming: base_core::machine::Streaming::Counting });
        assert!(wait_for(&link, 5.0, |e| matches!(e, Evt::Log(s) if s.contains("127.0.0.1:1"))));
    }
}
