use crate::Encoder;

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
}
