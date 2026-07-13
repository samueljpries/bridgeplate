//! THERMOplate — thermocouple measurement plate.

use crate::plates::{led_simple, plate_handle, TempScale};
use crate::Result;

plate_handle!(
    /// Handle to a THERMOplate. Create with [`crate::Bridge::thermo`].
    Thermo,
    "THERMO"
);

impl Thermo<'_> {
    led_simple!("THERMO");

    /// Read a thermocouple channel.
    /// C: `THERMO_getTEMP` / `THERMO_getTEMP_scale`.
    pub fn get_temp(&mut self, channel: u8, scale: TempScale) -> Result<f64> {
        self.bridge.cmd_parse(&format!(
            "THERMO.getTEMP({}, {}, {})",
            self.addr,
            channel,
            scale.code()
        ))
    }

    /// Read the cold-junction temperature.
    /// C: `THERMO_getCOLD` / `THERMO_getCOLD_scale`.
    pub fn get_cold(&mut self, scale: TempScale) -> Result<f64> {
        self.bridge.cmd_parse(&format!(
            "THERMO.getCOLD({}, {})",
            self.addr,
            scale.code()
        ))
    }

    /// Read the service-request flag. C: `THERMO_getSRQ`.
    pub fn get_srq(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("THERMO.getSRQ({})", self.addr))
    }

    /// Read and clear event flags. C: `THERMO_getEVENTS`.
    pub fn get_events(&mut self) -> Result<i32> {
        self.bridge
            .cmd_parse(&format!("THERMO.getEVENTS({})", self.addr))
    }
}
