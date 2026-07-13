# bridgeplate

Rust interface to the [Pi-Plates](https://pi-plates.com/) **BRIDGEplate** USB adapter and the plates stacked on it. An idiomatic port of the official C library ([pi-plates/BRIDGEplate.c](https://github.com/pi-plates/BRIDGEplate.c)).

Supports all plate types the C library supports: **ADC, BRIDGE, CURRENT, DAQC, DAQC2, DIGI, RELAY, RELAY2, THERMO**.

## How it works

The BRIDGEplate enumerates as a USB CDC serial device (VID `2E8A`, PID `10E3`, 115200 8N1). The host sends text commands like `DAQC2.getADC(1, 3)\n` and the device replies with one line. This crate finds the port, manages the protocol, and exposes typed, `Result`-based wrappers for every command.

Cross-platform: Windows, Linux (including Raspberry Pi), macOS — port discovery and I/O are handled by the [`serialport`](https://crates.io/crates/serialport) crate.

## Quick start

```rust
use bridgeplate::{Bridge, Result};

fn main() -> Result<()> {
    let mut bridge = Bridge::open()?;            // find + open by USB VID/PID
    println!("bridge: {}", bridge.id()?);
    println!("{}", bridge.poll()?);              // what's on the stack?

    let mut adc = bridge.adc(0)?;                 // ADCplate at address 0
    let volts = adc.get_adc(0)?;
    let all = adc.get_adc_all()?;                // Vec<f64>

    let mut daqc2 = bridge.daqc2(1)?;             // DAQC2plate at address 1
    daqc2.set_dout_bit(0)?;
    daqc2.set_dac(0, 1.25)?;
    Ok(())
}
```

Run the included example (written for an ADCplate at 0 + DAQC2plate at 1):

```
cargo run --example my_stack
```

See [API.md](API.md) for every function on every plate, with an example call for each.


## Port discovery

`Bridge::open()` searches serial ports for USB VID `2E8A` / PID `10E3`. Overrides:

- `BRIDGEPLATE_PORT=COM5` (or `/dev/ttyACM0`) — environment variable, skips discovery.
- `Bridge::open_path("COM5")` — explicit port.
- `Bridge::open_with(path, baud, timeout)` — full control.

On Linux, if discovery doesn't see USB metadata on your system, either enable the `libudev` feature (`bridgeplate = { version = "0.1", features = ["libudev"] }`, requires `libudev-dev`) or use one of the overrides above.

## Debugging

Set `BRIDGEPLATE_DEBUG=1` to echo every command and response to stderr (same as the C library).

## Error handling

Every fallible call returns `bridgeplate::Result<T>` (`Result<T, bridgeplate::Error>`). `Error` variants:

- `DeviceNotFound` — no BRIDGEplate matched the USB VID/PID during discovery.
- `Serial` / `Io` — the underlying serial port or transport failed.
- `EmptyResponse` — the device didn't reply before the read timeout (often a wrong address or plate type).
- `Parse` — the device replied, but the text didn't parse as the expected type.
- `Device` — the device replied with an explicit error string (e.g. `ERR ...`) instead of a value.
- `InvalidAddress` — a stack address outside the supported 0–7 range was passed to a plate handle constructor (e.g. `bridge.adc(8)`), rejected before anything is sent to the device.

## Testing

The protocol layer is testable without hardware — `Bridge::from_port` accepts any `Read + Write` transport:

```
cargo test
```

## Cross-compiling for Raspberry Pi

```
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

(Or use [`cross`](https://github.com/cross-rs/cross) to avoid setting up a linker.)

## License

MIT. Derived from the Pi-Plates C library by WallyWare (https://github.com/pi-plates/BRIDGEplate.c); see the upstream repository for its terms.
