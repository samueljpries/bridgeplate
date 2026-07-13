# bridgeplate API reference

Every function below is a thin wrapper around one BRIDGEplate text command. All
plate handles (`Adc`, `Current`, `Daqc`, `Daqc2`, `Digi`, `Relay`, `Relay2`,
`Thermo`) are obtained from a `Bridge` and borrow it for their lifetime, so only
one handle can be in scope at a time.

```rust
let mut bridge = Bridge::open()?;
let mut adc = bridge.adc(0)?; // handle borrows `bridge` until it's dropped; errors if addr > 7
```

- [Bridge (core)](#bridge-core)
- [Every plate: `get_addr`, `get_id`, `hw_rev`, `fw_rev`](#shared-plate-functions)
- [Every plate except DAQC2: `set_led`, `clr_led`, `toggle_led`](#shared-led-functions)
- [ADCplate](#adcplate)
- [CURRENTplate](#currentplate)
- [DAQCplate](#daqcplate)
- [DAQC2plate](#daqc2plate)
- [DIGIplate](#digiplate)
- [RELAYplate / RELAY2plate](#relayplate--relay2plate)
- [THERMOplate](#thermoplate)

---

## Bridge (core)

Methods on `Bridge` itself (`use bridgeplate::{Bridge, Result};`).

### `Bridge::open`
Discover the BRIDGEplate by USB VID/PID (or `BRIDGEPLATE_PORT`) and open it.
```rust
let mut bridge = Bridge::open()?;
```

### `Bridge::open_path`
Open a specific serial port directly, skipping discovery.
```rust
let mut bridge = Bridge::open_path("COM5")?;
```

### `Bridge::open_with`
Open a specific port with an explicit baud rate and read timeout.
```rust
use std::time::Duration;
let mut bridge = Bridge::open_with("COM5", 115_200, Duration::from_secs(2))?;
```

### `Bridge::find_port`
Return the OS port name of the BRIDGEplate without opening it.
```rust
let path = Bridge::find_port()?;
println!("found at {path}");
```

### `Bridge::from_port`
Wrap an already-open transport (e.g. a mock, for tests).
```rust
let mut bridge = Bridge::from_port(Box::new(my_port));
```

### `Bridge::cmd`
Escape hatch: send a raw command string and get the raw response line.
```rust
let resp = bridge.cmd("BRIDGE.getID()")?;
```

### `Bridge::id`
BRIDGEplate identification string.
```rust
println!("{}", bridge.id()?);
```

### `Bridge::hw_rev`
BRIDGEplate hardware revision.
```rust
println!("HW {}", bridge.hw_rev()?);
```

### `Bridge::fw_rev`
BRIDGEplate firmware revision.
```rust
println!("FW {}", bridge.fw_rev()?);
```

### `Bridge::reset_stack`
Reset every plate on the stack.
```rust
bridge.reset_stack()?;
```

### `Bridge::get_srq`
Read the BRIDGEplate's service-request flag.
```rust
let srq = bridge.get_srq()?;
```

### `Bridge::reset_bridge`
Reset the BRIDGEplate itself.
```rust
bridge.reset_bridge()?;
```

### `Bridge::help`
Built-in help text for the BRIDGE command class.
```rust
println!("{}", bridge.help()?);
```

### `Bridge::poll`
Scan all 8 stack addresses for every plate type; returns a `PollResult` that
implements `Display` in the same layout as the C library's `POLL()`.
```rust
println!("{}", bridge.poll()?);
```

### Plate handle constructors
Each borrows `bridge` mutably and takes a stack address, returning
`Err(Error::InvalidAddress)` if it's outside 0-7 (checked locally, before
anything is sent to the device).
```rust
let mut adc     = bridge.adc(0)?;
let mut current = bridge.current(0)?;
let mut daqc    = bridge.daqc(0)?;
let mut daqc2   = bridge.daqc2(1)?;
let mut digi    = bridge.digi(0)?;
let mut relay   = bridge.relay(0)?;
let mut relay2  = bridge.relay2(0)?;
let mut thermo  = bridge.thermo(0)?;
```

---

## Shared plate functions

Every plate handle (`Adc`, `Current`, `Daqc`, `Daqc2`, `Digi`, `Relay`,
`Relay2`, `Thermo`) has these four:

### `addr`
Stack address this handle points at (no command sent).
```rust
let a = adc.addr();
```

### `get_addr`
Confirm a plate of this type responds at this address.
```rust
let a = adc.get_addr()?;
```

### `get_id`
Identification string reported by the plate.
```rust
let id = adc.get_id()?;
```

### `hw_rev`
Hardware revision.
```rust
let hw = adc.hw_rev()?;
```

### `fw_rev`
Firmware revision.
```rust
let fw = adc.fw_rev()?;
```

## Shared LED functions

Every plate handle except `Daqc2` (which has its own bicolor `set_led`/`get_led`)
and `Daqc` (which addresses LEDs by index) has these three:

### `set_led`
```rust
adc.set_led()?;
```

### `clr_led`
```rust
adc.clr_led()?;
```

### `toggle_led`
```rust
adc.toggle_led()?;
```

---

## ADCplate

`let mut adc = bridge.adc(0)?;`

### `get_adc`
Read one input channel (volts).
```rust
let v = adc.get_adc(0)?;
```

### `sr_table`
Display the sample-rate table.
```rust
adc.sr_table()?;
```

### `init_adc`
(Re)initialize the ADC.
```rust
adc.init_adc()?;
```

### `get_adc_all`
All analog inputs at once.
```rust
let all: Vec<f64> = adc.get_adc_all()?;
```

### `get_s_all`
All single-ended inputs.
```rust
let s = adc.get_s_all()?;
```

### `get_d_all`
All differential inputs.
```rust
let d = adc.get_d_all()?;
```

### `get_i_all`
All current inputs.
```rust
let i = adc.get_i_all()?;
```

### `enable_events`
Enable event reporting.
```rust
adc.enable_events()?;
```

### `disable_events`
Disable event reporting.
```rust
adc.disable_events()?;
```

### `check_for_events`
Check whether events are pending.
```rust
let pending = adc.check_for_events()?;
```

### `get_events`
Read and clear the event flags.
```rust
let events = adc.get_events()?;
```

### `set_mode`
Set the operating mode.
```rust
adc.set_mode(1)?;
```

### `get_mode`
Get the operating mode.
```rust
let mode = adc.get_mode()?;
```

### `config_input`
Configure an input channel's sample rate, optionally its enable state too.
```rust
adc.config_input(0, 1000, None)?;
adc.config_input(0, 1000, Some(true))?;
```

### `enable_input`
Enable an input channel.
```rust
adc.enable_input(0)?;
```

### `disable_input`
Disable an input channel.
```rust
adc.disable_input(0)?;
```

### `read_single`
Blocking single conversion; `rate: None` uses the channel's configured rate.
```rust
let v = adc.read_single(0, None)?;
let v2 = adc.read_single(0, Some(1000))?;
```

### `start_single`
Start a single conversion without waiting.
```rust
adc.start_single(0, None)?;
```

### `get_single`
Fetch the result of a previously started single conversion.
```rust
let v = adc.get_single()?;
```

### `read_scan`
Blocking scan of all enabled channels.
```rust
let samples = adc.read_scan(None)?;
```

### `start_scan`
Start a scan without waiting.
```rust
adc.start_scan(None)?;
```

### `get_scan`
Fetch the results of a previously started scan.
```rust
let samples = adc.get_scan()?;
```

### `get_block`
Blocking block capture.
```rust
let block = adc.get_block(None)?;
```

### `start_block`
Start a block capture without waiting.
```rust
adc.start_block(None)?;
```

### `start_stream`
Start streaming.
```rust
adc.start_stream(None)?;
```

### `get_stream`
Fetch the next chunk of streamed samples.
```rust
let chunk = adc.get_stream()?;
```

### `stop_stream`
Stop streaming.
```rust
adc.stop_stream()?;
```

### `get_din_bit`
Read one digital input bit.
```rust
let on = adc.get_din_bit(0)?;
```

### `get_din_all`
Read all digital inputs as a byte.
```rust
let byte = adc.get_din_all()?;
```

### `enable_din_event`
Enable an event on a digital input.
```rust
adc.enable_din_event(0)?;
```

### `disable_din_event`
Disable an event on a digital input.
```rust
adc.disable_din_event(0)?;
```

### `config_trig`
Configure the trigger.
```rust
adc.config_trig(1)?;
```

### `start_trig`
Start the trigger.
```rust
adc.start_trig()?;
```

### `stop_trig`
Stop the trigger.
```rust
adc.stop_trig()?;
```

### `trigger_freq`
Set the trigger frequency (Hz).
```rust
adc.trigger_freq(100)?;
```

### `sw_trigger`
Issue a software trigger.
```rust
adc.sw_trigger()?;
```

### `max_trig_freq`
Maximum supported trigger frequency (Hz).
```rust
let max_hz = adc.max_trig_freq()?;
```

### `get_srq`
Read the service-request flag.
```rust
let srq = adc.get_srq()?;
```

### `help`
Built-in help text for the ADC command class.
```rust
println!("{}", adc.help()?);
```

---

## CURRENTplate

`let mut current = bridge.current(0)?;`

### `get_i`
Read one current channel.
```rust
let amps = current.get_i(0)?;
```

### `get_i_all`
Read all current channels.
```rust
let all = current.get_i_all()?;
```

### `help`
Built-in help text for the CURRENT command class.
```rust
println!("{}", current.help()?);
```

---

## DAQCplate

`let mut daqc = bridge.daqc(0)?;`

### `set_led` / `clr_led` / `toggle_led` / `get_led`
DAQC addresses LEDs by index (unlike the shared `led_simple` used elsewhere).
```rust
daqc.set_led(0)?;
daqc.clr_led(0)?;
daqc.toggle_led(0)?;
let state = daqc.get_led(0)?;
```

### `get_adc`
Read one ADC channel (volts).
```rust
let v = daqc.get_adc(0)?;
```

### `get_adc_all`
Read all ADC channels.
```rust
let all = daqc.get_adc_all()?;
```

### `get_din_bit`
Read one digital input bit.
```rust
let on = daqc.get_din_bit(0)?;
```

### `get_din_all`
Read all digital inputs as a byte.
```rust
let byte = daqc.get_din_all()?;
```

### `enable_din_int`
Enable an interrupt on a digital input.
```rust
daqc.enable_din_int(0)?;
```

### `disable_din_int`
Disable an interrupt on a digital input.
```rust
daqc.disable_din_int(0)?;
```

### `get_temp`
On-board temperature.
```rust
use bridgeplate::TempScale;
let c = daqc.get_temp(TempScale::Celsius)?;
```

### `set_dout_bit`
Set one digital output bit.
```rust
daqc.set_dout_bit(0)?;
```

### `clr_dout_bit`
Clear one digital output bit.
```rust
daqc.clr_dout_bit(0)?;
```

### `set_dout_all`
Write all digital outputs at once.
```rust
daqc.set_dout_all(0xFF)?;
```

### `get_dout_byte`
Read back the digital output byte.
```rust
let byte = daqc.get_dout_byte()?;
```

### `toggle_dout_bit`
Toggle one digital output bit.
```rust
daqc.toggle_dout_bit(0)?;
```

### `set_pwm`
Set a PWM channel (0-1023).
```rust
daqc.set_pwm(0, 512)?;
```

### `get_pwm`
Read back a PWM channel.
```rust
let duty = daqc.get_pwm(0)?;
```

### `set_dac`
Set a DAC output (volts).
```rust
daqc.set_dac(0, 1.25)?;
```

### `get_dac`
Read back a DAC output.
```rust
let v = daqc.get_dac(0)?;
```

### `get_range`
Supply/reference range.
```rust
let range = daqc.get_range()?;
```

### `int_enable`
Enable interrupts.
```rust
daqc.int_enable()?;
```

### `int_disable`
Disable interrupts.
```rust
daqc.int_disable()?;
```

### `get_int_flags`
Read and clear interrupt flags.
```rust
let flags = daqc.get_int_flags()?;
```

### `get_srq`
Read the service-request flag.
```rust
let srq = daqc.get_srq()?;
```

### `get_events`
Read event flags.
```rust
let events = daqc.get_events()?;
```

### `help`
Built-in help text for the DAQC command class.
```rust
println!("{}", daqc.help()?);
```

---

## DAQC2plate

`let mut daqc2 = bridge.daqc2(1)?;`

### `reset`
Reset the plate.
```rust
daqc2.reset()?;
```

### `int_enable`
Enable interrupts.
```rust
daqc2.int_enable()?;
```

### `int_disable`
Disable interrupts.
```rust
daqc2.int_disable()?;
```

### `get_int_flags`
Read and clear interrupt flags.
```rust
let flags = daqc2.get_int_flags()?;
```

### `set_dout_bit`
Set one digital output bit.
```rust
daqc2.set_dout_bit(0)?;
```

### `clr_dout_bit`
Clear one digital output bit.
```rust
daqc2.clr_dout_bit(0)?;
```

### `toggle_dout_bit`
Toggle one digital output bit.
```rust
daqc2.toggle_dout_bit(0)?;
```

### `set_dout_all`
Write all digital outputs at once.
```rust
daqc2.set_dout_all(0xFF)?;
```

### `get_dout_byte`
Read back the digital output byte.
```rust
let byte = daqc2.get_dout_byte()?;
```

### `get_din_bit`
Read one digital input bit.
```rust
let on = daqc2.get_din_bit(0)?;
```

### `enable_din_int`
Enable an interrupt on a digital input.
```rust
daqc2.enable_din_int(0)?;
```

### `disable_din_int`
Disable an interrupt on a digital input.
```rust
daqc2.disable_din_int(0)?;
```

### `get_din_all`
Read all digital inputs as a byte.
```rust
let byte = daqc2.get_din_all()?;
```

### `get_adc`
Read one ADC channel (volts).
```rust
let v = daqc2.get_adc(0)?;
```

### `get_adc_all`
Read all ADC channels.
```rust
let all = daqc2.get_adc_all()?;
```

### `set_dac`
Set a DAC output (volts).
```rust
daqc2.set_dac(0, 1.25)?;
```

### `get_dac`
Read back a DAC output.
```rust
let v = daqc2.get_dac(0)?;
```

### `set_led`
Set the (bicolor) LED color/state.
```rust
daqc2.set_led(1)?;
```

### `get_led`
Read the LED state.
```rust
let state = daqc2.get_led()?;
```

### `get_srq`
Read the service-request flag.
```rust
let srq = daqc2.get_srq()?;
```

### `get_events`
Read event flags.
```rust
let events = daqc2.get_events()?;
```

### `get_freq`
Measure frequency on the frequency input (Hz).
```rust
let hz = daqc2.get_freq()?;
```

### `set_pwm`
Set a PWM channel.
```rust
daqc2.set_pwm(0, 512)?;
```

### `get_pwm`
Read back a PWM channel.
```rust
let duty = daqc2.get_pwm(0)?;
```

### `fg_on`
Turn the function generator on.
```rust
daqc2.fg_on()?;
```

### `fg_off`
Turn the function generator off.
```rust
daqc2.fg_off()?;
```

### `fg_freq`
Set the output frequency (Hz).
```rust
daqc2.fg_freq(1000.0)?;
```

### `fg_type`
Set the waveform type (see Pi-Plates docs for codes).
```rust
daqc2.fg_type(0)?;
```

### `fg_level`
Set the output level (volts).
```rust
daqc2.fg_level(2.5)?;
```

### `set_srq`
Assert a service request.
```rust
daqc2.set_srq(1)?;
```

### `clr_srq`
Clear a service request.
```rust
daqc2.clr_srq(1)?;
```

### `motor_enable`
Enable a motor.
```rust
daqc2.motor_enable(0)?;
```

### `motor_disable`
Disable a motor.
```rust
daqc2.motor_disable(0)?;
```

### `motor_move`
Move a motor a number of steps.
```rust
daqc2.motor_move(0, 200)?;
```

### `motor_jog`
Jog a motor (run continuously).
```rust
daqc2.motor_jog(0)?;
```

### `motor_stop`
Stop a motor.
```rust
daqc2.motor_stop(0)?;
```

### `motor_dir`
Set a motor's direction.
```rust
daqc2.motor_dir(0, 1)?;
```

### `motor_rate`
Set a motor's step rate.
```rust
daqc2.motor_rate(0, 500)?;
```

### `motor_off`
Remove power from a motor.
```rust
daqc2.motor_off(0)?;
```

### `motor_int_enable`
Enable a motor's move-complete interrupt.
```rust
daqc2.motor_int_enable(0)?;
```

### `motor_int_disable`
Disable a motor's move-complete interrupt.
```rust
daqc2.motor_int_disable(0)?;
```

### `start_osc`
Start the oscilloscope function.
```rust
daqc2.start_osc()?;
```

### `stop_osc`
Stop the oscilloscope function.
```rust
daqc2.stop_osc()?;
```

### `run_osc`
Run a sweep.
```rust
daqc2.run_osc()?;
```

### `set_osc_channel`
Select the scope channel(s).
```rust
daqc2.set_osc_channel(0)?;
```

### `set_osc_sweep`
Set the sweep rate.
```rust
daqc2.set_osc_sweep(1)?;
```

### `get_osc_traces`
Fetch captured trace data.
```rust
let traces = daqc2.get_osc_traces()?;
```

### `set_osc_trigger`
Configure the scope trigger.
```rust
daqc2.set_osc_trigger(1)?;
```

### `trig_osc_now`
Force a trigger now.
```rust
daqc2.trig_osc_now()?;
```

### `help`
Built-in help text for the DAQC2 command class.
```rust
println!("{}", daqc2.help()?);
```

---

## DIGIplate

`let mut digi = bridge.digi(0)?;`

### `set_led` / `clr_led` / `toggle_led`
Shared LED functions (see [above](#shared-led-functions)).
```rust
digi.set_led()?;
```

### `get_din`
Read one digital input.
```rust
let on = digi.get_din(0)?;
```

### `get_din_all`
Read all digital inputs.
```rust
let bits: u16 = digi.get_din_all()?;
```

### `get_freq`
Measure frequency on one input (Hz).
```rust
let hz = digi.get_freq(0)?;
```

### `get_freq_all`
Measure frequency on all inputs.
```rust
let all = digi.get_freq_all()?;
```

### `enable_event`
Enable an event on one input.
```rust
digi.enable_event(0)?;
```

### `disable_event`
Disable an event on one input.
```rust
digi.disable_event(0)?;
```

### `get_events`
Read and clear event flags.
```rust
let events = digi.get_events()?;
```

### `get_srq`
Read the service-request flag.
```rust
let srq = digi.get_srq()?;
```

---

## RELAYplate / RELAY2plate

Identical APIs; `RELAY2` is a second, independent command class at the same
address space.
```rust
let mut relay = bridge.relay(0)?;
let mut relay2 = bridge.relay2(0)?;
```

### `set_led` / `clr_led` / `toggle_led`
Shared LED functions (see [above](#shared-led-functions)).
```rust
relay.set_led()?;
```

### `relay_on`
Energize relay `relay` (1-based).
```rust
relay.relay_on(1)?;
```

### `relay_off`
De-energize relay `relay`.
```rust
relay.relay_off(1)?;
```

### `relay_toggle`
Toggle relay `relay`.
```rust
relay.relay_toggle(1)?;
```

### `relay_all`
Set all relays from a bit mask.
```rust
relay.relay_all(0b0000_1111)?;
```

### `relay_state`
Read the state of all relays as a bit mask.
```rust
let state = relay.relay_state()?;
```

---

## THERMOplate

`let mut thermo = bridge.thermo(0)?;`

### `set_led` / `clr_led` / `toggle_led`
Shared LED functions (see [above](#shared-led-functions)).
```rust
thermo.set_led()?;
```

### `get_temp`
Read a thermocouple channel.
```rust
use bridgeplate::TempScale;
let c = thermo.get_temp(0, TempScale::Celsius)?;
```

### `get_cold`
Read the cold-junction temperature.
```rust
let cold_c = thermo.get_cold(TempScale::Celsius)?;
```

### `get_srq`
Read the service-request flag.
```rust
let srq = thermo.get_srq()?;
```

### `get_events`
Read and clear event flags.
```rust
let events = thermo.get_events()?;
```
