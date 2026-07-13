//! Rust interface to the Pi-Plates **BRIDGEplate** USB adapter and the plates
//! stacked on it (ADC, CURRENT, DAQC, DAQC2, DIGI, RELAY, RELAY2, THERMO).
//!
//! This is an idiomatic port of the official C library
//! (<https://github.com/pi-plates/BRIDGEplate.c>). The BRIDGEplate presents a
//! USB CDC serial port (VID `2E8A`, PID `10E3`, 115200 8N1) and speaks a
//! simple text protocol: the host sends `CLASS.method(args)\n` and the device
//! replies with one line of text.
//!
//! # Example
//!
//! ```no_run
//! use bridgeplate::{Bridge, Result};
//!
//! fn main() -> Result<()> {
//!     let mut bridge = Bridge::open()?;          // find + open by USB VID/PID
//!     println!("bridge: {}", bridge.id()?);
//!
//!     let mut adc = bridge.adc(0)?;               // ADCplate at address 0
//!     println!("ch0 = {} V", adc.get_adc(0)?);
//!
//!     let mut daqc2 = bridge.daqc2(1)?;           // DAQC2plate at address 1
//!     daqc2.set_dout_bit(0)?;
//!     daqc2.set_dac(0, 1.25)?;
//!     Ok(())
//! }
//! ```
//!
//! # Environment variables
//!
//! * `BRIDGEPLATE_PORT` — skip USB discovery and open this port (e.g. `COM5`
//!   or `/dev/ttyACM0`).
//! * `BRIDGEPLATE_DEBUG` — if set, every command and response is echoed to
//!   stderr (same behavior as the C library).

mod error;
pub mod plates;

pub use error::{Error, Result};
pub use plates::adc::Adc;
pub use plates::current::Current;
pub use plates::daqc::Daqc;
pub use plates::daqc2::Daqc2;
pub use plates::digi::Digi;
pub use plates::relay::{Relay, Relay2};
pub use plates::thermo::Thermo;
pub use plates::TempScale;

use std::fmt;
use std::io::{self, Read, Write};
use std::time::Duration;

use serialport::{ClearBuffer, DataBits, FlowControl, Parity, SerialPortType, StopBits};

/// USB vendor ID of the BRIDGEplate (Raspberry Pi RP2040).
pub const USB_VID: u16 = 0x2E8A;
/// USB product ID of the BRIDGEplate.
pub const USB_PID: u16 = 0x10E3;
/// Default baud rate.
pub const DEFAULT_BAUD: u32 = 115_200;
/// Default per-read timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(2);

const MAX_RESPONSE: usize = 4096;

/// Anything that can carry the BRIDGEplate byte stream.
///
/// Implemented automatically for every `Read + Write` type, including the
/// serial ports opened by this crate and in-memory mocks used in tests.
pub trait Port: Read + Write {}
impl<T: Read + Write> Port for T {}

/// A connection to a BRIDGEplate.
///
/// Owns the serial port. Methods named after the C `BRIDGE_*` functions live
/// directly on this type; per-plate functions are reached through the handle
/// constructors ([`Bridge::adc`], [`Bridge::daqc2`], ...).
pub struct Bridge {
    port: Box<dyn Port>,
    debug: bool,
}

impl Bridge {
    // ------------------------------------------------------------------
    // Construction
    // ------------------------------------------------------------------

    /// Find the BRIDGEplate's serial port by USB VID/PID.
    ///
    /// Returns the OS port name (e.g. `COM5`, `/dev/ttyACM0`).
    pub fn find_port() -> Result<String> {
        for p in serialport::available_ports()? {
            if let SerialPortType::UsbPort(info) = &p.port_type {
                if info.vid == USB_VID && info.pid == USB_PID {
                    return Ok(p.port_name.clone());
                }
            }
        }
        Err(Error::DeviceNotFound)
    }

    /// Discover and open the BRIDGEplate (the equivalent of `BRIDGEplate_init`).
    ///
    /// If the `BRIDGEPLATE_PORT` environment variable is set, discovery is
    /// skipped and that port is opened instead.
    pub fn open() -> Result<Self> {
        if let Ok(path) = std::env::var("BRIDGEPLATE_PORT") {
            return Self::open_path(&path);
        }
        let path = Self::find_port()?;
        Self::open_path(&path)
    }

    /// Open a specific serial port with default baud rate and timeout.
    pub fn open_path(path: &str) -> Result<Self> {
        Self::open_with(path, DEFAULT_BAUD, DEFAULT_TIMEOUT)
    }

    /// Open a specific serial port with explicit baud rate and read timeout.
    pub fn open_with(path: &str, baud: u32, timeout: Duration) -> Result<Self> {
        let mut port = serialport::new(path, baud)
            .data_bits(DataBits::Eight)
            .parity(Parity::None)
            .stop_bits(StopBits::One)
            .flow_control(FlowControl::None)
            .timeout(timeout)
            .open()?;

        // The RP2040 USB CDC firmware watches DTR to detect a connected host;
        // without it the firmware may never enter its command loop.
        let _ = port.write_data_terminal_ready(true);
        let _ = port.write_request_to_send(true);

        // Opening a USB CDC port toggles DTR, which can reset the RP2040.
        // Give the firmware a moment to come back up, then discard any
        // startup banner it printed in the meantime.
        std::thread::sleep(Duration::from_millis(100));
        let _ = port.clear(ClearBuffer::All);

        Ok(Self::from_port(Box::new(port)))
    }

    /// Build a `Bridge` on top of an already-open transport.
    ///
    /// Useful for tests (in-memory mocks) or unusual transports.
    pub fn from_port(port: Box<dyn Port>) -> Self {
        Bridge {
            port,
            debug: std::env::var_os("BRIDGEPLATE_DEBUG").is_some(),
        }
    }

    // ------------------------------------------------------------------
    // Core protocol
    // ------------------------------------------------------------------

    /// Send a raw command (without trailing newline) and return the response
    /// line, with CR/LF stripped.
    ///
    /// This is the escape hatch: every other method in the crate is a typed
    /// wrapper around `cmd`. Equivalent to `CMD()` in the C library.
    pub fn cmd(&mut self, command: &str) -> Result<String> {
        if self.debug {
            eprintln!("[DEBUG] Sending command: {command}");
        }
        self.port.write_all(command.as_bytes())?;
        self.port.write_all(b"\n")?;
        self.port.flush()?;

        let mut resp: Vec<u8> = Vec::new();
        let mut byte = [0u8; 1];
        loop {
            if resp.len() >= MAX_RESPONSE {
                break;
            }
            match self.port.read(&mut byte) {
                Ok(0) => break,
                Ok(_) => match byte[0] {
                    b'\n' => break,
                    b'\r' => {}
                    b => resp.push(b),
                },
                Err(e) if e.kind() == io::ErrorKind::TimedOut => break,
                Err(e) => return Err(e.into()),
            }
        }

        let response = String::from_utf8_lossy(&resp).into_owned();
        if self.debug {
            eprintln!("[DEBUG] Response: '{response}'");
        }

        if let Some(message) = response.trim_start().strip_prefix("ERR") {
            if self.debug {
                eprintln!("[DEBUG] Device reported an error for {command:?}: {response}");
            }
            return Err(Error::Device {
                command: command.to_owned(),
                message: message.trim().to_owned(),
            });
        }

        Ok(response)
    }

    /// Send a command and parse the (trimmed) response with `FromStr`.
    pub(crate) fn cmd_parse<T: std::str::FromStr>(&mut self, command: &str) -> Result<T> {
        let resp = self.cmd(command)?;
        let trimmed = resp.trim();
        if trimmed.is_empty() {
            return Err(Error::EmptyResponse {
                command: command.to_owned(),
            });
        }
        trimmed.parse().map_err(|_| Error::Parse {
            command: command.to_owned(),
            response: resp.clone(),
        })
    }

    /// Send a command and return the trimmed, non-empty string response.
    pub(crate) fn cmd_string(&mut self, command: &str) -> Result<String> {
        let resp = self.cmd(command)?;
        let trimmed = resp.trim();
        if trimmed.is_empty() {
            return Err(Error::EmptyResponse {
                command: command.to_owned(),
            });
        }
        Ok(trimmed.to_owned())
    }

    /// Send a command whose response carries no useful value.
    ///
    /// The response line is still read (and discarded) to keep the protocol
    /// in sync, matching the C library's behavior for `void` functions.
    pub(crate) fn cmd_ok(&mut self, command: &str) -> Result<()> {
        self.cmd(command).map(|_| ())
    }

    /// Send a command and parse a comma-separated list of numbers.
    pub(crate) fn cmd_vec(&mut self, command: &str) -> Result<Vec<f64>> {
        let resp = self.cmd(command)?;
        let trimmed = resp.trim();
        if trimmed.is_empty() {
            return Err(Error::EmptyResponse {
                command: command.to_owned(),
            });
        }
        trimmed
            .split(',')
            .map(|tok| {
                tok.trim().parse::<f64>().map_err(|_| Error::Parse {
                    command: command.to_owned(),
                    response: resp.clone(),
                })
            })
            .collect()
    }

    /// Send a command and read a multi-line block terminated by `<<<END>>>`.
    ///
    /// Equivalent to `dispBlock()` in the C library, except the text is
    /// returned instead of printed.
    pub(crate) fn disp_block(&mut self, command: &str) -> Result<String> {
        if self.debug {
            eprintln!("[DEBUG] Sending command: {command}");
        }
        self.port.write_all(command.as_bytes())?;
        self.port.write_all(b"\n")?;
        self.port.flush()?;

        let mut out = String::new();
        let mut buf = [0u8; 1024];
        loop {
            match self.port.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    out.push_str(&String::from_utf8_lossy(&buf[..n]));
                    if let Some(pos) = out.find("<<<END>>>") {
                        out.truncate(pos);
                        break;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::TimedOut => break,
                Err(e) => return Err(e.into()),
            }
        }
        if self.debug {
            eprintln!("[DEBUG] Response block: {} bytes", out.len());
        }
        Ok(out)
    }

    // ------------------------------------------------------------------
    // BRIDGE plate functions (C: BRIDGE_*)
    // ------------------------------------------------------------------

    /// BRIDGEplate identification string (`BRIDGE.getID`).
    pub fn id(&mut self) -> Result<String> {
        self.cmd_string("BRIDGE.getID()")
    }

    /// BRIDGEplate hardware revision (`BRIDGE.getHWrev`).
    pub fn hw_rev(&mut self) -> Result<f64> {
        self.cmd_parse("BRIDGE.getHWrev()")
    }

    /// BRIDGEplate firmware revision (`BRIDGE.getFWrev`).
    pub fn fw_rev(&mut self) -> Result<f64> {
        self.cmd_parse("BRIDGE.getFWrev()")
    }

    /// Reset all plates on the stack (`BRIDGE.resetSTACK`).
    pub fn reset_stack(&mut self) -> Result<()> {
        self.cmd_ok("BRIDGE.resetSTACK()")
    }

    /// Read the service-request flag (`BRIDGE.getSRQ`).
    pub fn get_srq(&mut self) -> Result<i32> {
        self.cmd_parse("BRIDGE.getSRQ()")
    }

    /// Reset the BRIDGEplate itself (`BRIDGE.resetBRIDGE`).
    pub fn reset_bridge(&mut self) -> Result<()> {
        self.cmd_ok("BRIDGE.resetBRIDGE()")
    }

    /// Return the BRIDGEplate's built-in help text (`BRIDGE.help`).
    pub fn help(&mut self) -> Result<String> {
        self.disp_block("BRIDGE.help()")
    }

    // ------------------------------------------------------------------
    // Plate handle constructors
    // ------------------------------------------------------------------

    /// Reject stack addresses outside the 0–7 range every plate supports.
    fn check_addr(addr: u8) -> Result<()> {
        if addr > 7 {
            return Err(Error::InvalidAddress { addr });
        }
        Ok(())
    }

    /// Handle to an ADCplate at stack address `addr` (0–7).
    pub fn adc(&mut self, addr: u8) -> Result<Adc<'_>> {
        Self::check_addr(addr)?;
        Ok(Adc { bridge: self, addr })
    }

    /// Handle to a CURRENTplate at stack address `addr` (0–7).
    pub fn current(&mut self, addr: u8) -> Result<Current<'_>> {
        Self::check_addr(addr)?;
        Ok(Current { bridge: self, addr })
    }

    /// Handle to a DAQCplate at stack address `addr` (0–7).
    pub fn daqc(&mut self, addr: u8) -> Result<Daqc<'_>> {
        Self::check_addr(addr)?;
        Ok(Daqc { bridge: self, addr })
    }

    /// Handle to a DAQC2plate at stack address `addr` (0–7).
    pub fn daqc2(&mut self, addr: u8) -> Result<Daqc2<'_>> {
        Self::check_addr(addr)?;
        Ok(Daqc2 { bridge: self, addr })
    }

    /// Handle to a DIGIplate at stack address `addr` (0–7).
    pub fn digi(&mut self, addr: u8) -> Result<Digi<'_>> {
        Self::check_addr(addr)?;
        Ok(Digi { bridge: self, addr })
    }

    /// Handle to a RELAYplate at stack address `addr` (0–7).
    pub fn relay(&mut self, addr: u8) -> Result<Relay<'_>> {
        Self::check_addr(addr)?;
        Ok(Relay { bridge: self, addr })
    }

    /// Handle to a RELAY2plate at stack address `addr` (0–7).
    pub fn relay2(&mut self, addr: u8) -> Result<Relay2<'_>> {
        Self::check_addr(addr)?;
        Ok(Relay2 { bridge: self, addr })
    }

    /// Handle to a THERMOplate at stack address `addr` (0–7).
    pub fn thermo(&mut self, addr: u8) -> Result<Thermo<'_>> {
        Self::check_addr(addr)?;
        Ok(Thermo { bridge: self, addr })
    }

    // ------------------------------------------------------------------
    // POLL
    // ------------------------------------------------------------------

    /// Poll all 8 stack addresses for every plate type (C: `POLL()`).
    ///
    /// Unlike the C version this returns the results instead of printing
    /// them; `PollResult` implements `Display` in the same layout as the C
    /// output if you just want to print it.
    pub fn poll(&mut self) -> Result<PollResult> {
        const CLASSES: [&str; 8] = [
            "ADC", "CURRENT", "DAQC", "DAQC2", "DIGI", "RELAY", "RELAY2", "THERMO",
        ];
        let mut result = PollResult::default();
        for addr in 0..8u8 {
            for (ci, class) in CLASSES.iter().enumerate() {
                let resp = self.cmd(&format!("{class}.getADDR({addr})"))?;
                let found = resp.trim().as_bytes().first() == Some(&(b'0' + addr));
                let slot = match ci {
                    0 => &mut result.adc,
                    1 => &mut result.current,
                    2 => &mut result.daqc,
                    3 => &mut result.daqc2,
                    4 => &mut result.digi,
                    5 => &mut result.relay,
                    6 => &mut result.relay2,
                    _ => &mut result.thermo,
                };
                slot[addr as usize] = found;
            }
        }
        Ok(result)
    }
}

impl fmt::Debug for Bridge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bridge").field("debug", &self.debug).finish_non_exhaustive()
    }
}

/// Which plate types answered at which stack addresses. See [`Bridge::poll`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PollResult {
    /// ADCplates found at addresses 0–7.
    pub adc: [bool; 8],
    /// CURRENTplates found at addresses 0–7.
    pub current: [bool; 8],
    /// DAQCplates found at addresses 0–7.
    pub daqc: [bool; 8],
    /// DAQC2plates found at addresses 0–7.
    pub daqc2: [bool; 8],
    /// DIGIplates found at addresses 0–7.
    pub digi: [bool; 8],
    /// RELAYplates found at addresses 0–7.
    pub relay: [bool; 8],
    /// RELAY2plates found at addresses 0–7.
    pub relay2: [bool; 8],
    /// THERMOplates found at addresses 0–7.
    pub thermo: [bool; 8],
}

impl fmt::Display for PollResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn row(f: &mut fmt::Formatter<'_>, name: &str, plates: &[bool; 8]) -> fmt::Result {
            write!(f, "{name:<15}")?;
            for (i, present) in plates.iter().enumerate() {
                if *present {
                    write!(f, "{i}")?;
                } else {
                    write!(f, "-")?;
                }
            }
            writeln!(f)
        }
        row(f, "ADCplates:", &self.adc)?;
        row(f, "CURRENTplates:", &self.current)?;
        row(f, "DAQCplates:", &self.daqc)?;
        row(f, "DAQC2plates:", &self.daqc2)?;
        row(f, "DIGIplates:", &self.digi)?;
        row(f, "RELAYplates:", &self.relay)?;
        row(f, "RELAY2plates:", &self.relay2)?;
        row(f, "THERMOplates:", &self.thermo)
    }
}

// ----------------------------------------------------------------------
// Tests (in-memory mock port; no hardware required)
// ----------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::io::Cursor;
    use std::rc::Rc;

    /// Mock serial port: `rx` is what the "device" will send, `tx` records
    /// everything the host wrote.
    struct MockPort {
        rx: Cursor<Vec<u8>>,
        tx: Rc<RefCell<Vec<u8>>>,
    }

    impl Read for MockPort {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.rx.read(buf)
        }
    }

    impl Write for MockPort {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.tx.borrow_mut().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn mock_bridge(device_sends: &str) -> (Bridge, Rc<RefCell<Vec<u8>>>) {
        let tx = Rc::new(RefCell::new(Vec::new()));
        let port = MockPort {
            rx: Cursor::new(device_sends.as_bytes().to_vec()),
            tx: Rc::clone(&tx),
        };
        (Bridge::from_port(Box::new(port)), tx)
    }

    fn sent(tx: &Rc<RefCell<Vec<u8>>>) -> String {
        String::from_utf8(tx.borrow().clone()).unwrap()
    }

    #[test]
    fn cmd_round_trip() {
        let (mut b, tx) = mock_bridge("2.483\r\n\n");
        let resp = b.cmd("ADC.getADC(0, 3)").unwrap();
        assert_eq!(resp, "2.483");
        assert_eq!(sent(&tx), "ADC.getADC(0, 3)\n");
    }

    #[test]
    fn parse_number() {
        let (mut b, _tx) = mock_bridge("2.483\n\n");
        let v: f64 = b.cmd_parse("ADC.getADC(0, 3)").unwrap();
        assert!((v - 2.483).abs() < 1e-9);
    }

    #[test]
    fn parse_vector() {
        let (mut b, _tx) = mock_bridge("1.0, 2.5, 3.25, 4\n\n");
        let v = b.cmd_vec("ADC.getADCall(0)").unwrap();
        assert_eq!(v, vec![1.0, 2.5, 3.25, 4.0]);
    }

    #[test]
    fn empty_response_is_error() {
        let (mut b, _tx) = mock_bridge("");
        let err = b.cmd_parse::<f64>("ADC.getADC(0, 0)").unwrap_err();
        assert!(matches!(err, Error::EmptyResponse { .. }));
    }

    #[test]
    fn device_error_reply_is_device_error() {
        let (mut b, _tx) = mock_bridge("ERR bad channel\n\n");
        let err = b.cmd_parse::<f64>("ADC.getADC(0, 99)").unwrap_err();
        assert!(matches!(err, Error::Device { .. }));
    }

    #[test]
    fn unparseable_reply_is_parse_error() {
        let (mut b, _tx) = mock_bridge("not a number\n\n");
        let err = b.cmd_parse::<f64>("ADC.getADC(0, 0)").unwrap_err();
        assert!(matches!(err, Error::Parse { .. }));
    }

    #[test]
    fn out_of_range_address_is_rejected() {
        let (mut b, _tx) = mock_bridge("");
        let err = b.adc(8).unwrap_err();
        assert!(matches!(err, Error::InvalidAddress { addr: 8 }));
    }

    #[test]
    fn daqc2_set_dac_formats_two_decimals() {
        let (mut b, tx) = mock_bridge("ok\n\n");
        b.daqc2(1).unwrap().set_dac(0, 3.3).unwrap();
        assert_eq!(sent(&tx), "DAQC2.setDAC(1, 0, 3.30)\n");
    }

    #[test]
    fn adc_read_single_optional_rate() {
        let (mut b, tx) = mock_bridge("1.5\n2.5\n");
        let v1 = b.adc(0).unwrap().read_single(2, None).unwrap();
        let v2 = b.adc(0).unwrap().read_single(2, Some(1000)).unwrap();
        assert_eq!((v1, v2), (1.5, 2.5));
        assert_eq!(
            sent(&tx),
            "ADC.readSINGLE(0, 2)\nADC.readSINGLE(0, 2, 1000)\n"
        );
    }

    #[test]
    fn thermo_temp_scale_matches_c_encoding() {
        // The C library sends (int)'c' == 99, (int)'f' == 102, (int)'k' == 107.
        let (mut b, tx) = mock_bridge("21.5\n\n");
        let t = b.thermo(2).unwrap().get_temp(1, TempScale::Celsius).unwrap();
        assert!((t - 21.5).abs() < 1e-9);
        assert_eq!(sent(&tx), "THERMO.getTEMP(2, 1, 99)\n");
    }

    #[test]
    fn disp_block_stops_at_end_marker() {
        let (mut b, tx) = mock_bridge("line one\nline two\n<<<END>>>ignored");
        let text = b.disp_block("ADC.help()").unwrap();
        assert_eq!(text, "line one\nline two\n");
        assert_eq!(sent(&tx), "ADC.help()\n");
    }

    #[test]
    fn poll_display_layout() {
        let mut r = PollResult::default();
        r.adc[0] = true;
        r.daqc2[1] = true;
        let s = r.to_string();
        assert!(s.contains("ADCplates:     0-------"));
        assert!(s.contains("DAQC2plates:   -1------"));
    }
}
