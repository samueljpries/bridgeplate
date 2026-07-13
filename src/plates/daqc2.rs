//! DAQC2plate — second-generation data-acquisition and control plate.

use crate::plates::plate_handle;
use crate::Result;

plate_handle!(
    /// Handle to a DAQC2plate. Create with [`crate::Bridge::daqc2`].
    Daqc2,
    "DAQC2"
);

impl Daqc2<'_> {
    /// Reset the plate. C: `DAQC2_RESET`.
    pub fn reset(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("DAQC2.RESET({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Interrupts
    // ------------------------------------------------------------------

    /// Enable interrupts. C: `DAQC2_intEnable`.
    pub fn int_enable(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.intEnable({})", self.addr))
    }

    /// Disable interrupts. C: `DAQC2_intDisable`.
    pub fn int_disable(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.intDisable({})", self.addr))
    }

    /// Read and clear interrupt flags. C: `DAQC2_getINTflags`.
    pub fn get_int_flags(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getINTflags({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Digital output
    // ------------------------------------------------------------------

    /// Set one digital output bit. C: `DAQC2_setDOUTbit`.
    pub fn set_dout_bit(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.setDOUTbit({}, {})", self.addr, bit))
    }

    /// Clear one digital output bit. C: `DAQC2_clrDOUTbit`.
    pub fn clr_dout_bit(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.clrDOUTbit({}, {})", self.addr, bit))
    }

    /// Toggle one digital output bit. C: `DAQC2_toggleDOUTbit`.
    pub fn toggle_dout_bit(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.toggleDOUTbit({}, {})", self.addr, bit))
    }

    /// Write all digital outputs at once. C: `DAQC2_setDOUTall`.
    pub fn set_dout_all(&mut self, value: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.setDOUTall({}, {})", self.addr, value))
    }

    /// Read back the digital output byte. C: `DAQC2_getDOUTbyte`.
    pub fn get_dout_byte(&mut self) -> Result<u8> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getDOUTbyte({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Digital input
    // ------------------------------------------------------------------

    /// Read one digital input bit. C: `DAQC2_getDINbit`.
    pub fn get_din_bit(&mut self, bit: u8) -> Result<bool> {
        let v: u8 = self
            .bridge
            .cmd_parse(&format!("DAQC2.getDINbit({}, {})", self.addr, bit))?;
        Ok(v != 0)
    }

    /// Enable an interrupt on a digital input. C: `DAQC2_enableDINint`.
    pub fn enable_din_int(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.enableDINint({}, {})", self.addr, bit))
    }

    /// Disable an interrupt on a digital input. C: `DAQC2_disableDINint`.
    pub fn disable_din_int(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.disableDINint({}, {})", self.addr, bit))
    }

    /// Read all digital inputs as a byte. C: `DAQC2_getDINall`.
    pub fn get_din_all(&mut self) -> Result<u8> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getDINall({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Analog input / output
    // ------------------------------------------------------------------

    /// Read one ADC channel (volts). C: `DAQC2_getADC`.
    pub fn get_adc(&mut self, channel: u8) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getADC({}, {})", self.addr, channel))
    }

    /// Read all ADC channels. C: `DAQC2_getADCall`.
    pub fn get_adc_all(&mut self) -> Result<Vec<f64>> {
        self.bridge
            .cmd_vec(&format!("DAQC2.getADCall({})", self.addr))
    }

    /// Set a DAC output (volts, sent with two decimals like the C library).
    /// C: `DAQC2_setDAC`.
    pub fn set_dac(&mut self, channel: u8, volts: f64) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC2.setDAC({}, {}, {:.2})",
            self.addr, channel, volts
        ))
    }

    /// Read back a DAC output. C: `DAQC2_getDAC`.
    pub fn get_dac(&mut self, channel: u8) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getDAC({}, {})", self.addr, channel))
    }

    // ------------------------------------------------------------------
    // LED (bicolor — value selects the color/state)
    // ------------------------------------------------------------------

    /// Set the LED color/state. C: `DAQC2_setLED`.
    pub fn set_led(&mut self, value: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.setLED({}, {})", self.addr, value))
    }

    /// Read the LED state. C: `DAQC2_getLED`.
    pub fn get_led(&mut self) -> Result<u8> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getLED({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Status / frequency
    // ------------------------------------------------------------------

    /// Read the service-request flag. C: `DAQC2_getSRQ`.
    pub fn get_srq(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getSRQ({})", self.addr))
    }

    /// Read event flags. C: `DAQC2_getEVENTS`.
    pub fn get_events(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getEVENTS({})", self.addr))
    }

    /// Measure frequency on the frequency input (Hz). C: `DAQC2_getFREQ`.
    pub fn get_freq(&mut self) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getFREQ({})", self.addr))
    }

    // ------------------------------------------------------------------
    // PWM
    // ------------------------------------------------------------------

    /// Set a PWM channel. C: `DAQC2_setPWM`.
    pub fn set_pwm(&mut self, channel: u8, value: u16) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC2.setPWM({}, {}, {})",
            self.addr, channel, value
        ))
    }

    /// Read back a PWM channel. C: `DAQC2_getPWM`.
    pub fn get_pwm(&mut self, channel: u8) -> Result<u16> {
        self.bridge
            .cmd_parse(&format!("DAQC2.getPWM({}, {})", self.addr, channel))
    }

    // ------------------------------------------------------------------
    // Function generator
    // ------------------------------------------------------------------

    /// Turn the function generator on. C: `DAQC2_fgON`.
    pub fn fg_on(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("DAQC2.fgON({})", self.addr))
    }

    /// Turn the function generator off. C: `DAQC2_fgOFF`.
    pub fn fg_off(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("DAQC2.fgOFF({})", self.addr))
    }

    /// Set the output frequency (Hz, sent with two decimals). C: `DAQC2_fgFREQ`.
    pub fn fg_freq(&mut self, freq: f64) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.fgFREQ({}, {:.2})", self.addr, freq))
    }

    /// Set the waveform type (see Pi-Plates docs for codes). C: `DAQC2_fgTYPE`.
    pub fn fg_type(&mut self, wave_type: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.fgTYPE({}, {})", self.addr, wave_type))
    }

    /// Set the output level (volts, sent with two decimals). C: `DAQC2_fgLEVEL`.
    pub fn fg_level(&mut self, level: f64) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.fgLEVEL({}, {:.2})", self.addr, level))
    }

    // ------------------------------------------------------------------
    // SRQ
    // ------------------------------------------------------------------

    /// Assert a service request. C: `DAQC2_setSRQ`.
    pub fn set_srq(&mut self, value: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.setSRQ({}, {})", self.addr, value))
    }

    /// Clear a service request. C: `DAQC2_clrSRQ`.
    pub fn clr_srq(&mut self, value: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.clrSRQ({}, {})", self.addr, value))
    }

    // ------------------------------------------------------------------
    // Stepper motor control
    // ------------------------------------------------------------------

    /// Enable a motor. C: `DAQC2_motorENABLE`.
    pub fn motor_enable(&mut self, motor: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.motorENABLE({}, {})", self.addr, motor))
    }

    /// Disable a motor. C: `DAQC2_motorDISABLE`.
    pub fn motor_disable(&mut self, motor: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.motorDISABLE({}, {})", self.addr, motor))
    }

    /// Move a motor a number of steps. C: `DAQC2_motorMOVE`.
    pub fn motor_move(&mut self, motor: u8, steps: i32) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC2.motorMOVE({}, {}, {})",
            self.addr, motor, steps
        ))
    }

    /// Jog a motor (run continuously). C: `DAQC2_motorJOG`.
    pub fn motor_jog(&mut self, motor: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.motorJOG({}, {})", self.addr, motor))
    }

    /// Stop a motor. C: `DAQC2_motorSTOP`.
    pub fn motor_stop(&mut self, motor: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.motorSTOP({}, {})", self.addr, motor))
    }

    /// Set a motor's direction. C: `DAQC2_motorDIR`.
    pub fn motor_dir(&mut self, motor: u8, dir: u8) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC2.motorDIR({}, {}, {})",
            self.addr, motor, dir
        ))
    }

    /// Set a motor's step rate. C: `DAQC2_motorRATE`.
    pub fn motor_rate(&mut self, motor: u8, rate: u32) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC2.motorRATE({}, {}, {})",
            self.addr, motor, rate
        ))
    }

    /// Remove power from a motor. C: `DAQC2_motorOFF`.
    pub fn motor_off(&mut self, motor: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.motorOFF({}, {})", self.addr, motor))
    }

    /// Enable a motor's move-complete interrupt. C: `DAQC2_motorINTenable`.
    pub fn motor_int_enable(&mut self, motor: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.motorINTenable({}, {})", self.addr, motor))
    }

    /// Disable a motor's move-complete interrupt. C: `DAQC2_motorINTdisable`.
    pub fn motor_int_disable(&mut self, motor: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.motorINTdisable({}, {})", self.addr, motor))
    }

    // ------------------------------------------------------------------
    // Oscilloscope
    // ------------------------------------------------------------------

    /// Start the oscilloscope function. C: `DAQC2_startOSC`.
    pub fn start_osc(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.startOSC({})", self.addr))
    }

    /// Stop the oscilloscope function. C: `DAQC2_stopOSC`.
    pub fn stop_osc(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("DAQC2.stopOSC({})", self.addr))
    }

    /// Run a sweep. C: `DAQC2_runOSC`.
    pub fn run_osc(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("DAQC2.runOSC({})", self.addr))
    }

    /// Select the scope channel(s). C: `DAQC2_setOSCchannel`.
    pub fn set_osc_channel(&mut self, channel: u8) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC2.setOSCchannel({}, {})",
            self.addr, channel
        ))
    }

    /// Set the sweep rate. C: `DAQC2_setOSCsweep`.
    pub fn set_osc_sweep(&mut self, sweep: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.setOSCsweep({}, {})", self.addr, sweep))
    }

    /// Fetch captured trace data. C: `DAQC2_getOSCtraces`.
    pub fn get_osc_traces(&mut self) -> Result<Vec<f64>> {
        self.bridge
            .cmd_vec(&format!("DAQC2.getOSCtraces({})", self.addr))
    }

    /// Configure the scope trigger. C: `DAQC2_setOSCtrigger`.
    pub fn set_osc_trigger(&mut self, trigger: u8) -> Result<()> {
        self.bridge.cmd_ok(&format!(
            "DAQC2.setOSCtrigger({}, {})",
            self.addr, trigger
        ))
    }

    /// Force a trigger now. C: `DAQC2_trigOSCnow`.
    pub fn trig_osc_now(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DAQC2.trigOSCnow({})", self.addr))
    }

    /// Built-in help text for the DAQC2 command class. C: `DAQC2_help`.
    pub fn help(&mut self) -> Result<String> {
        self.bridge.disp_block("DAQC2.help()")
    }
}
