//! Example for a stack with an ADCplate at address 0 and a DAQC2plate at
//! address 1 (Sam's setup).
//!
//! Run with the BRIDGEplate plugged in over USB:
//!     cargo run --example my_stack

use bridgeplate::{Bridge, Result};

fn main() -> Result<()> {
    // Finds the BRIDGEplate by USB VID/PID (2E8A:10E3) and opens it.
    // Set BRIDGEPLATE_PORT=COM5 (or /dev/ttyACM0) to skip discovery.
    let mut bridge = Bridge::open()?;

    println!(
        "BRIDGEplate: {} (HW {}, FW {})",
        bridge.id()?,
        bridge.hw_rev()?,
        bridge.fw_rev()?
    );

    // Show everything on the stack (same layout as the C library's POLL()).
    println!("{}", bridge.poll()?);

    // --- ADCplate at address 0 -----------------------------------------
    let mut adc = bridge.adc(0)?;
    println!("ADCplate: {} (FW {})", adc.get_id()?, adc.fw_rev()?);

    let v = adc.get_adc(0)?;
    println!("ADC ch0: {v:.4} V");

    let all = adc.get_adc_all()?;
    println!("ADC all channels: {all:?}");

    // --- DAQC2plate at address 1 ----------------------------------------
    let mut daqc2 = bridge.daqc2(1)?;
    println!("DAQC2plate: {} (FW {})", daqc2.get_id()?, daqc2.fw_rev()?);

    daqc2.set_dout_bit(0)?; // digital output 0 high
    daqc2.set_dac(0, 1.25)?; // DAC channel 0 to 1.25 V
    println!("DAQC2 ADC ch0: {:.4} V", daqc2.get_adc(0)?);
    println!("DAQC2 DIN byte: {:#04x}", daqc2.get_din_all()?);
    daqc2.clr_dout_bit(0)?; // digital output 0 low

    Ok(())
}
