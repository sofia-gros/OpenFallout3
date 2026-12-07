//! Draft port of eight large audio functions from one canon staging unit
//! (address window 0x00bc0000). Every unmodelled callee and every
//! unidentified global is a named seam: calls are recorded in order in a
//! seam log, and values that canon reads from them are supplied as inputs.
//! No behaviour is invented.

pub mod clone_buffer;
pub mod common;
pub mod manager_update;
pub mod msg_dispatch;
pub mod msg_dispatch2;
pub mod msg_dispatch3;
pub mod msg_dispatch_tests;
pub mod position_update;
pub mod prepare_buffer;
pub mod stream_update;
pub mod target_update;
pub mod wave_load;
