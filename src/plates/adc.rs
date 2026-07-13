//! ADCplate — precision analog-to-digital converter plate.

use crate::plates::{led_simple, plate_handle};
use crate::Result;

plate_handle!(
    /// Handle to an ADCplate. Create with [`crate::Bridge::adc`].
    Adc,
    "ADC"
);

impl Adc<'_> {
    led_simple!("ADC");

    // ------------------------------------------------------------------
    // Basic reads
    // ------------------------------------------------------------------

    /// Read one input channel (volts). C: `ADC_getADC`.
    pub fn get_adc(&mut self, channel: u8) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("ADC.getADC({}, {})", self.addr, channel))
    }

    /// Display the sample-rate table. C: `ADC_srTable`.
    pub fn sr_table(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("ADC.srTable({})", self.addr))
    }

    /// (Re)initialize the ADC. C: `ADC_initADC`.
    pub fn init_adc(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("ADC.initADC({})", self.addr))
    }

    /// All analog inputs at once. C: `ADC_getADCall`.
    pub fn get_adc_all(&mut self) -> Result<Vec<f64>> {
        self.bridge.cmd_vec(&format!("ADC.getADCall({})", self.addr))
    }

    /// All single-ended inputs. C: `ADC_getSall`.
    pub fn get_s_all(&mut self) -> Result<Vec<f64>> {
        self.bridge.cmd_vec(&format!("ADC.getSall({})", self.addr))
    }

    /// All differential inputs. C: `ADC_getDall`.
    pub fn get_d_all(&mut self) -> Result<Vec<f64>> {
        self.bridge.cmd_vec(&format!("ADC.getDall({})", self.addr))
    }

    /// All current inputs. C: `ADC_getIall`.
    pub fn get_i_all(&mut self) -> Result<Vec<f64>> {
        self.bridge.cmd_vec(&format!("ADC.getIall({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Events
    // ------------------------------------------------------------------

    /// Enable event reporting. C: `ADC_enableEVENTS`.
    pub fn enable_events(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.enableEVENTS({})", self.addr))
    }

    /// Disable event reporting. C: `ADC_disableEVENTS`.
    pub fn disable_events(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.disableEVENTS({})", self.addr))
    }

    /// Check whether events are pending. C: `ADC_check4EVENTS`.
    pub fn check_for_events(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("ADC.check4EVENTS({})", self.addr))
    }

    /// Read and clear the event flags. C: `ADC_getEVENTS`.
    pub fn get_events(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("ADC.getEVENTS({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Mode / input configuration
    // ------------------------------------------------------------------

    /// Set the operating mode. C: `ADC_setMODE`.
    pub fn set_mode(&mut self, mode: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.setMODE({}, {})", self.addr, mode))
    }

    /// Get the operating mode. C: `ADC_getMODE`.
    pub fn get_mode(&mut self) -> Result<i32> {
        self.bridge.cmd_parse(&format!("ADC.getMODE({})", self.addr))
    }

    /// Configure an input channel's sample rate, optionally also setting its
    /// enable state. C: `ADC_configINPUT` / `ADC_configINPUT_enable`.
    pub fn config_input(
        &mut self,
        channel: u8,
        sample_rate: u32,
        enable: Option<bool>,
    ) -> Result<()> {
        let cmd = match enable {
            None => format!(
                "ADC.configINPUT({}, {}, {})",
                self.addr, channel, sample_rate
            ),
            Some(e) => format!(
                "ADC.configINPUT({}, {}, {}, {})",
                self.addr, channel, sample_rate, e as u8
            ),
        };
        self.bridge.cmd_ok(&cmd)
    }

    /// Enable an input channel. C: `ADC_enableINPUT`.
    pub fn enable_input(&mut self, channel: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.enableINPUT({}, {})", self.addr, channel))
    }

    /// Disable an input channel. C: `ADC_disableINPUT`.
    pub fn disable_input(&mut self, channel: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.disableINPUT({}, {})", self.addr, channel))
    }

    // ------------------------------------------------------------------
    // Single conversions
    // ------------------------------------------------------------------

    /// Blocking single conversion; `rate` of `None` uses the channel's
    /// configured rate. C: `ADC_readSINGLE` / `ADC_readSINGLE_rate`.
    pub fn read_single(&mut self, channel: u8, rate: Option<u32>) -> Result<f64> {
        let cmd = match rate {
            None => format!("ADC.readSINGLE({}, {})", self.addr, channel),
            Some(r) => format!("ADC.readSINGLE({}, {}, {})", self.addr, channel, r),
        };
        self.bridge.cmd_parse(&cmd)
    }

    /// Start a single conversion without waiting.
    /// C: `ADC_startSINGLE` / `ADC_startSINGLE_rate`.
    pub fn start_single(&mut self, channel: u8, rate: Option<u32>) -> Result<()> {
        let cmd = match rate {
            None => format!("ADC.startSINGLE({}, {})", self.addr, channel),
            Some(r) => format!("ADC.startSINGLE({}, {}, {})", self.addr, channel, r),
        };
        self.bridge.cmd_ok(&cmd)
    }

    /// Fetch the result of a previously started single conversion.
    /// C: `ADC_getSINGLE`.
    pub fn get_single(&mut self) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("ADC.getSINGLE({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Scans
    // ------------------------------------------------------------------

    /// Blocking scan of all enabled channels.
    /// C: `ADC_readSCAN` / `ADC_readSCAN_rate`.
    pub fn read_scan(&mut self, rate: Option<u32>) -> Result<Vec<f64>> {
        let cmd = match rate {
            None => format!("ADC.readSCAN({})", self.addr),
            Some(r) => format!("ADC.readSCAN({}, {})", self.addr, r),
        };
        self.bridge.cmd_vec(&cmd)
    }

    /// Start a scan without waiting. C: `ADC_startSCAN` / `ADC_startSCAN_rate`.
    pub fn start_scan(&mut self, rate: Option<u32>) -> Result<()> {
        let cmd = match rate {
            None => format!("ADC.startSCAN({})", self.addr),
            Some(r) => format!("ADC.startSCAN({}, {})", self.addr, r),
        };
        self.bridge.cmd_ok(&cmd)
    }

    /// Fetch the results of a previously started scan. C: `ADC_getSCAN`.
    pub fn get_scan(&mut self) -> Result<Vec<f64>> {
        self.bridge.cmd_vec(&format!("ADC.getSCAN({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Block capture
    // ------------------------------------------------------------------

    /// Blocking block capture. C: `ADC_getBLOCK` / `ADC_getBLOCK_rate`.
    pub fn get_block(&mut self, rate: Option<u32>) -> Result<Vec<f64>> {
        let cmd = match rate {
            None => format!("ADC.getBLOCK({})", self.addr),
            Some(r) => format!("ADC.getBLOCK({}, {})", self.addr, r),
        };
        self.bridge.cmd_vec(&cmd)
    }

    /// Start a block capture without waiting.
    /// C: `ADC_startBLOCK` / `ADC_startBLOCK_rate`.
    pub fn start_block(&mut self, rate: Option<u32>) -> Result<()> {
        let cmd = match rate {
            None => format!("ADC.startBLOCK({})", self.addr),
            Some(r) => format!("ADC.startBLOCK({}, {})", self.addr, r),
        };
        self.bridge.cmd_ok(&cmd)
    }

    // ------------------------------------------------------------------
    // Streaming
    // ------------------------------------------------------------------

    /// Start streaming. C: `ADC_startSTREAM` / `ADC_startSTREAM_rate`.
    pub fn start_stream(&mut self, rate: Option<u32>) -> Result<()> {
        let cmd = match rate {
            None => format!("ADC.startSTREAM({})", self.addr),
            Some(r) => format!("ADC.startSTREAM({}, {})", self.addr, r),
        };
        self.bridge.cmd_ok(&cmd)
    }

    /// Fetch the next chunk of streamed samples. C: `ADC_getSTREAM`.
    pub fn get_stream(&mut self) -> Result<Vec<f64>> {
        self.bridge
            .cmd_vec(&format!("ADC.getSTREAM({})", self.addr))
    }

    /// Stop streaming. C: `ADC_stopSTREAM`.
    pub fn stop_stream(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.stopSTREAM({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Digital inputs
    // ------------------------------------------------------------------

    /// Read one digital input bit. C: `ADC_getDINbit`.
    pub fn get_din_bit(&mut self, bit: u8) -> Result<bool> {
        let v: u8 = self
            .bridge
            .cmd_parse(&format!("ADC.getDINbit({}, {})", self.addr, bit))?;
        Ok(v != 0)
    }

    /// Read all digital inputs as a byte. C: `ADC_getDINall`.
    pub fn get_din_all(&mut self) -> Result<u8> {
        self.bridge
            .cmd_parse(&format!("ADC.getDINall({})", self.addr))
    }

    /// Enable an event on a digital input. C: `ADC_enableDINevent`.
    pub fn enable_din_event(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.enableDINevent({}, {})", self.addr, bit))
    }

    /// Disable an event on a digital input. C: `ADC_disableDINevent`.
    pub fn disable_din_event(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.disableDINevent({}, {})", self.addr, bit))
    }

    // ------------------------------------------------------------------
    // Triggering
    // ------------------------------------------------------------------

    /// Configure the trigger. C: `ADC_configTRIG`.
    pub fn config_trig(&mut self, config: u32) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.configTRIG({}, {})", self.addr, config))
    }

    /// Start the trigger. C: `ADC_startTRIG`.
    pub fn start_trig(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("ADC.startTRIG({})", self.addr))
    }

    /// Stop the trigger. C: `ADC_stopTRIG`.
    pub fn stop_trig(&mut self) -> Result<()> {
        self.bridge.cmd_ok(&format!("ADC.stopTRIG({})", self.addr))
    }

    /// Set the trigger frequency (Hz). C: `ADC_triggerFREQ`.
    pub fn trigger_freq(&mut self, freq: u32) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.triggerFREQ({}, {})", self.addr, freq))
    }

    /// Issue a software trigger. C: `ADC_swTRIGGER`.
    pub fn sw_trigger(&mut self) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("ADC.swTRIGGER({})", self.addr))
    }

    /// Maximum supported trigger frequency (Hz). C: `ADC_maxTRIGfreq`.
    pub fn max_trig_freq(&mut self) -> Result<u32> {
        self.bridge
            .cmd_parse(&format!("ADC.maxTRIGfreq({})", self.addr))
    }

    // ------------------------------------------------------------------
    // Misc
    // ------------------------------------------------------------------

    /// Read the service-request flag. C: `ADC_getSRQ`.
    pub fn get_srq(&mut self) -> Result<i32> {
        self.bridge.cmd_parse(&format!("ADC.getSRQ({})", self.addr))
    }

    /// Built-in help text for the ADC command class. C: `ADC_help`.
    pub fn help(&mut self) -> Result<String> {
        self.bridge.disp_block("ADC.help()")
    }
}
