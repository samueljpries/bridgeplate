//! CURRENTplate — current measurement plate.

use crate::plates::{led_simple, plate_handle};
use crate::Result;

plate_handle!(
    /// Handle to a CURRENTplate. Create with [`crate::Bridge::current`].
    Current,
    "CURRENT"
);

impl Current<'_> {
    led_simple!("CURRENT");

    /// Read one current channel. C: `CURRENT_getI`.
    pub fn get_i(&mut self, channel: u8) -> Result<f64> {
        self.bridge
            .cmd_parse(&format!("CURRENT.getI({}, {})", self.addr, channel))
    }

    /// Read all current channels. C: `CURRENT_getIall`.
    pub fn get_i_all(&mut self) -> Result<Vec<f64>> {
        self.bridge
            .cmd_vec(&format!("CURRENT.getIall({})", self.addr))
    }

    /// Built-in help text for the CURRENT command class. C: `CURRENT_help`.
    pub fn help(&mut self) -> Result<String> {
        self.bridge.disp_block("CURRENT.help()")
    }
}
