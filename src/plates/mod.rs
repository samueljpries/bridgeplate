//! Per-plate handles. Construct them through [`crate::Bridge`]
//! (e.g. [`crate::Bridge::adc`], [`crate::Bridge::daqc2`]).

pub mod adc;
pub mod current;
pub mod daqc;
pub mod daqc2;
pub mod digi;
pub mod relay;
pub mod thermo;

/// Temperature scale for DAQC/THERMO temperature reads.
///
/// Encoded on the wire exactly like the C library: the ASCII value of
/// `'c'`, `'f'`, or `'k'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TempScale {
    /// Degrees Celsius (default).
    #[default]
    Celsius,
    /// Degrees Fahrenheit.
    Fahrenheit,
    /// Kelvin.
    Kelvin,
}

impl TempScale {
    pub(crate) fn code(self) -> u32 {
        match self {
            TempScale::Celsius => 'c' as u32,
            TempScale::Fahrenheit => 'f' as u32,
            TempScale::Kelvin => 'k' as u32,
        }
    }
}

/// Generates a plate-handle struct plus the four functions every plate type
/// shares in the C library: `getADDR`, `getID`, `getHWrev`, `getFWrev`.
macro_rules! plate_handle {
    ($(#[$meta:meta])* $name:ident, $class:literal) => {
        $(#[$meta])*
        #[derive(Debug)]
        pub struct $name<'b> {
            pub(crate) bridge: &'b mut crate::Bridge,
            pub(crate) addr: u8,
        }

        impl $name<'_> {
            /// Stack address this handle points at.
            pub fn addr(&self) -> u8 {
                self.addr
            }

            /// Confirms a plate of this type responds at this address
            /// (returns the address it reports).
            pub fn get_addr(&mut self) -> crate::Result<u8> {
                self.bridge
                    .cmd_parse(&format!(concat!($class, ".getADDR({})"), self.addr))
            }

            /// Identification string reported by the plate.
            pub fn get_id(&mut self) -> crate::Result<String> {
                self.bridge
                    .cmd_string(&format!(concat!($class, ".getID({})"), self.addr))
            }

            /// Hardware revision.
            pub fn hw_rev(&mut self) -> crate::Result<f64> {
                self.bridge
                    .cmd_parse(&format!(concat!($class, ".getHWrev({})"), self.addr))
            }

            /// Firmware revision.
            pub fn fw_rev(&mut self) -> crate::Result<f64> {
                self.bridge
                    .cmd_parse(&format!(concat!($class, ".getFWrev({})"), self.addr))
            }
        }
    };
}
pub(crate) use plate_handle;

/// Generates the simple one-argument LED functions (`setLED(addr)` etc.)
/// used by ADC, CURRENT, DIGI, RELAY, RELAY2, and THERMO plates.
macro_rules! led_simple {
    ($class:literal) => {
        /// Turn the status LED on.
        pub fn set_led(&mut self) -> crate::Result<()> {
            self.bridge
                .cmd_ok(&format!(concat!($class, ".setLED({})"), self.addr))
        }

        /// Turn the status LED off.
        pub fn clr_led(&mut self) -> crate::Result<()> {
            self.bridge
                .cmd_ok(&format!(concat!($class, ".clrLED({})"), self.addr))
        }

        /// Toggle the status LED.
        pub fn toggle_led(&mut self) -> crate::Result<()> {
            self.bridge
                .cmd_ok(&format!(concat!($class, ".toggleLED({})"), self.addr))
        }
    };
}
pub(crate) use led_simple;
