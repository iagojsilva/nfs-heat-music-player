//! The rules of the player. Nothing here opens a window or an audio device,
//! so all of it can be tested on any machine.

mod order;

pub use order::arrange;
