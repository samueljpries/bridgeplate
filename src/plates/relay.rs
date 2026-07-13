//! RELAYplate and RELAY2plate — mechanical relay plates.
//!
//! The two plate types have identical APIs but different command classes,
//! so both handles are generated from one macro.

use crate::plates::{led_simple, plate_handle};

macro_rules! relay_impl {
    ($(#[$meta:meta])* $name:ident, $class:literal) => {
        plate_handle!($(#[$meta])* $name, $class);

        impl $name<'_> {
            led_simple!($class);

            /// Energize relay `relay` (1-based). C: `relayON`.
            pub fn relay_on(&mut self, relay: u8) -> crate::Result<()> {
                self.bridge
                    .cmd_ok(&format!(concat!($class, ".relayON({}, {})"), self.addr, relay))
            }

            /// De-energize relay `relay`. C: `relayOFF`.
            pub fn relay_off(&mut self, relay: u8) -> crate::Result<()> {
                self.bridge
                    .cmd_ok(&format!(concat!($class, ".relayOFF({}, {})"), self.addr, relay))
            }

            /// Toggle relay `relay`. C: `relayTOGGLE`.
            pub fn relay_toggle(&mut self, relay: u8) -> crate::Result<()> {
                self.bridge.cmd_ok(&format!(
                    concat!($class, ".relayTOGGLE({}, {})"),
                    self.addr, relay
                ))
            }

            /// Set all relays from a bit mask. C: `relayALL`.
            pub fn relay_all(&mut self, value: u8) -> crate::Result<()> {
                self.bridge
                    .cmd_ok(&format!(concat!($class, ".relayALL({}, {})"), self.addr, value))
            }

            /// Read the state of all relays as a bit mask. C: `relaySTATE`.
            pub fn relay_state(&mut self) -> crate::Result<u8> {
                self.bridge
                    .cmd_parse(&format!(concat!($class, ".relaySTATE({})"), self.addr))
            }
        }
    };
}

relay_impl!(
    /// Handle to a RELAYplate. Create with [`crate::Bridge::relay`].
    Relay,
    "RELAY"
);

relay_impl!(
    /// Handle to a RELAY2plate. Create with [`crate::Bridge::relay2`].
    Relay2,
    "RELAY2"
);
