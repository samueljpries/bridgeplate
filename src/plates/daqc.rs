//! DAQCplate — original data-acquisition and control plate.

use crate::plates::{plate_handle, TempScale};
use crate::Result;

plate_handle!(
    /// Handle to a DAQCplate. Create with [`crate::Bridge::daqc`].
    Daqc,
    "DAQC"
);

impl Daqc<'_> {
    // ------------------------------------------------------------------
    // LEDs (DAQC has multiple, addressed by index)
    // ------------------------------------------------------------------

    /// Turn LED `led` on. C: `DAQC_setLED`.
    pub fn set_led(&mut self, led: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.setLED({}, {})", self.addr, led))
    }

    /// Turn LED `led` off. C: `DAQC_clrLED`.
    pub fn clr_led(&mut self, led: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.clrLED({}, {})", self.addr, led))
    }

    /// Toggle LED `led`. C: `DAQC_toggleLED`.
    pub fn toggle_led(&mut self, led: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.toggleLED({}, {})", self.addr, led))
    }

    /// Read LED state. C: `DAQC_getLED`.
    pub fn get_led(&mut self, led: u8) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DAQC.getLED({}, {})", self.addr, led))
    }

    // ------------------------------------------------------------------
    // Analog input
    // ------------------------------------------------------------------

    /// Read one ADC channel (volts). C: `DAQC_getADC`.
    pub fn get_adc(&mut self, channel: u8) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DAQC.getADC({}, {})", self.addr, channel))
    }

    /// Read all ADC channels. C: `DAQC_getADCall`.
    pub fn get_adc_all(&mut self) -> Result<Vec<f64>> {
        self.bridge
            .cmd_vec(&format!("DAQC.getADCall({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Digital input
    // ------------------------------------------------------------------

    /// Read one digital input bit. C: `DAQC_getDINbit`.
    pub fn get_din_bit(&mut self, bit: u8) -> Result<bool> {
        let v: u8 = self
            .bridge
            .cmd_parse(&format!("DAQC.getDINbit({}, {})", self.addr, bit))?;
        Ok(v != 0)
    }

    /// Read all digital inputs as a byte. C: `DAQC_getDINall`.
    pub fn get_din_all(&mut self) -> Result<u8> {
        self.bridge
            .cmd_parse(&format!("DAQC.getDINall({})", self.addr))
    }

    /// Enable an interrupt on a digital input. C: `DAQC_enableDINint`.
    pub fn enable_din_int(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.enableDINint({}, {})", self.addr, bit))
    }

    /// Disable an interrupt on a digital input. C: `DAQC_disableDINint`.
    pub fn disable_din_int(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.disableDINint({}, {})", self.addr, bit))
    }

    // ------------------------------------------------------------------
    // Temperature
    // ------------------------------------------------------------------

    /// On-board temperature. C: `DAQC_getTEMP` / `DAQC_getTEMP_scale`.
    pub fn get_temp(&mut self, scale: TempScale) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DAQC.getTEMP({}, {})", self.addr, scale.code()))
    }

    // ------------------------------------------------------------------
    // Digital output
    // ------------------------------------------------------------------

    /// Set one digital output bit. C: `DAQC_setDOUTbit`.
    pub fn set_dout_bit(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.setDOUTbit({}, {})", self.addr, bit))
    }

    /// Clear one digital output bit. C: `DAQC_clrDOUTbit`.
    pub fn clr_dout_bit(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.clrDOUTbit({}, {})", self.addr, bit))
    }

    /// Write all digital outputs at once. C: `DAQC_setDOUTall`.
    pub fn set_dout_all(&mut self, value: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.setDOUTall({}, {})", self.addr, value))
    }

    /// Read back the digital output byte. C: `DAQC_getDOUTbyte`.
    pub fn get_dout_byte(&mut self) -> Result<u8> {
        self.bridge
            .cmd_parse(&format!("DAQC.getDOUTbyte({})", self.addr))
    }

    /// Toggle one digital output bit. C: `DAQC_toggleDOUTbit`.
    pub fn toggle_dout_bit(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.toggleDOUTbit({}, {})", self.addr, bit))
    }

    // ------------------------------------------------------------------
    // PWM / DAC
    // ------------------------------------------------------------------

    /// Set a PWM channel (0–1023). C: `DAQC_setPWM`.
    pub fn set_pwm(&mut self, channel: u8, value: u16) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.setPWM({}, {}, {})", self.addr, channel, value))
    }

    /// Read back a PWM channel. C: `DAQC_getPWM`.
    pub fn get_pwm(&mut self, channel: u8) -> Result<u16> {
        self.bridge
            .cmd_parse(&format!("DAQC.getPWM({}, {})", self.addr, channel))
    }

    /// Set a DAC output (volts, sent with two decimals like the C library).
    /// C: `DAQC_setDAC`.
    pub fn set_dac(&mut self, channel: u8, volts: f64) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC.setDAC({}, {}, {:.2})",
            self.addr, channel, volts
        ))
    }

    /// Read back a DAC output. C: `DAQC_getDAC`.
    pub fn get_dac(&mut self, channel: u8) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DAQC.getDAC({}, {})", self.addr, channel))
    }

    /// Supply/reference range. C: `DAQC_getRANGE`.
    pub fn get_range(&mut self) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DAQC.getRANGE({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Interrupts / status
    // ------------------------------------------------------------------

    /// Enable interrupts. C: `DAQC_intENABLE`.
    pub fn int_enable(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.intENABLE({})", self.addr))
    }

    /// Disable interrupts. C: `DAQC_intDISABLE`.
    pub fn int_disable(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC.intDISABLE({})", self.addr))
    }

    /// Read and clear interrupt flags. C: `DAQC_getINTflags`.
    pub fn get_int_flags(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DAQC.getINTflags({})", self.addr))
    }

    /// Read the service-request flag. C: `DAQC_getSRQ`.
    pub fn get_srq(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DAQC.getSRQ({})", self.addr))
    }

    /// Read event flags. C: `DAQC_getEVENTS`.
    pub fn get_events(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DAQC.getEVENTS({})", self.addr))
    }

    /// Built-in help text for the DAQC command class. C: `DAQC_help`.
    pub fn help(&mut self) -> Result<String> {
        self.bridge.disp_block("DAQC.help()")
    }
}
