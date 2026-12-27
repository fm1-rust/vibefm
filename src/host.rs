use crate::{Button, Encoder};
use core::ffi::CStr;

/// Translation of key, pad and MIDI note input during initialization.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NoteMode {
    /// Receive the original key, pad and MIDI events.
    #[default]
    Raw,
    /// Receive normalized note events from the keyboard and MIDI. Optionally
    /// include pads and let the firmware manage the keyboard octave itself.
    Notes { pads: bool, own_octave: bool },
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl NoteMode {
    pub(crate) fn flags(self) -> i32 {
        match self {
            Self::Raw => 0,
            Self::Notes { pads, own_octave } => {
                1 | (i32::from(own_octave) << 1) | (i32::from(pads) << 2)
            }
        }
    }
}

/// SDK operations available to initialization and the serialized control flow.
/// A native test can implement this trait to record an instrument's outputs.
pub trait ControlHost {
    /// Set the pitch output in volts, in the range 0 to 5.
    fn set_cv(&mut self, volts: f32);
    /// Set the gate high or low, independently of the pitch output.
    fn set_gate(&mut self, high: bool);
    /// Report an encoder position on the current frame, normalized to 0–1.
    /// A bipolar encoder has its midpoint at 0.5.
    fn set_encoder(&mut self, encoder: Encoder, value: f32, bipolar: bool);

    /// Update the brightness of one RGB pad. The color is 0xRRGGBB.
    fn set_pad(&mut self, _pad: u8, _rgb: u32, _level: f32) {}
    /// Update a button light. The color is 0xRRGGBB.
    fn set_button(&mut self, _button: Button, _rgb: u32, _level: f32) {}
    /// Supply a caption of up to seven bytes. An empty caption clears it.
    fn label(&mut self, _button: Button, _text: &CStr) {}
    /// Query a saved file's byte length. Missing files return None.
    fn size(&mut self, _name: &CStr) -> Option<usize> {
        None
    }
    /// Read synchronously and return the number of initialized bytes read.
    fn read(&mut self, _name: &CStr, _buffer: &mut [u8]) -> Option<usize> {
        None
    }
    /// Save synchronously. False indicates failure or unavailable storage.
    fn write(&mut self, _name: &CStr, _bytes: &[u8]) -> bool {
        false
    }
    /// Request a change on explicit user input. The host may ignore it.
    /// Never echo play state observed from the host.
    /// True means submitted, with confirmation still up to the host.
    fn request_play(&mut self, _playing: bool) -> bool {
        false
    }
    /// Request a session tempo on a user gesture, never on a received update.
    fn request_tempo(&mut self, _bpm: f32) {}
}
