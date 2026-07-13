//! DIGIplate — digital input / frequency measurement plate.

use crate::plates::{led_simple, plate_handle};
use crate::Result;

plate_handle!(
    /// Handle to a DIGIplate. Create with [`crate::Bridge::digi`].
    Digi,
    "DIGI"
);

impl Digi<'_> {
    led_simple!("DIGI");

    /// Read one digital input. C: `DIGI_getDIN`.
    pub fn get_din(&mut self, bit: u8) -> Result<bool> {
        let v: u8 = self
            .bridge
            .cmd_parse(&format!("DIGI.getDIN({}, {})", self.addr, bit))?;
        Ok(v != 0)
    }

    /// Read all digital inputs. C: `DIGI_getDINall`.
    pub fn get_din_all(&mut self) -> Result<u16> {
        self.bridge
            .cmd_parse(&format!("DIGI.getDINall({})", self.addr))
    }

    /// Measure frequency on one input (Hz). C: `DIGI_getFREQ`.
    pub fn get_freq(&mut self, bit: u8) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("DIGI.getFREQ({}, {})", self.addr, bit))
    }

    /// Measure frequency on all inputs. C: `DIGI_getFREQall`.
    pub fn get_freq_all(&mut self) -> Result<Vec<f64>> {
        self.bridge
            .cmd_vec(&format!("DIGI.getFREQall({})", self.addr))
    }

    /// Enable an event on one input. C: `DIGI_enableEVENT`.
    pub fn enable_event(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DIGI.enableEVENT({}, {})", self.addr, bit))
    }

    /// Disable an event on one input. C: `DIGI_disableEVENT`.
    pub fn disable_event(&mut self, bit: u8) -> Result<()> {
        self.bridge
            .cmd_ok(&format!("DIGI.disableEVENT({}, {})", self.addr, bit))
    }

    /// Read and clear event flags. C: `DIGI_getEVENTS`.
    pub fn get_events(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DIGI.getEVENTS({})", self.addr))
    }

    /// Read the service-request flag. C: `DIGI_getSRQ`.
    pub fn get_srq(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("DIGI.getSRQ({})", self.addr))
    }
}
