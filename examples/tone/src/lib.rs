#![cfg_attr(target_arch = "wasm32", no_std)]
#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use vibefm::{
    AudioBlock, Button, ControlHost, Event, Firmware, Framebuffer, NoteMode, NoteSource, WIDTH,
};

static SOUNDING: AtomicBool = AtomicBool::new(false);

pub struct Tone;
pub struct Control {
    held: Option<(NoteSource, u8, u8)>,
    latched: bool,
}
pub struct Oscillator {
    phase: f32,
    increment: f32,
}

impl Firmware for Tone {
    type Control = Control;
    type Audio = Oscillator;
    const NOTES: NoteMode = NoteMode::Notes {
        pads: true,
        own_octave: false,
    };

    fn init(rate: f32, host: &mut impl ControlHost) -> (Control, Oscillator) {
        SOUNDING.store(false, Relaxed);
        host.set_gate(false);
        (
            Control {
                held: None,
                latched: false,
            },
            Oscillator {
                phase: 0.0,
                increment: 440.0 / rate,
            },
        )
    }

    fn event(state: &mut Control, host: &mut impl ControlHost, event: Event) {
        match event {
            Event::Note {
                note,
                source,
                channel,
                down,
                ..
            } => {
                let key = (source, channel, note);
                if down {
                    state.held = Some(key);
                } else if state.held == Some(key) {
                    state.held = None;
                }
            }
            Event::Button {
                button: Button::F1,
                down: true,
            } => state.latched = !state.latched,
            _ => return,
        }
        let sounding = state.latched || state.held.is_some();
        host.set_gate(sounding);
        SOUNDING.store(sounding, Relaxed);
    }

    fn draw(state: &mut Control, _: &mut impl ControlHost, mut frame: Framebuffer<'_>) {
        let pixels = frame.pixels_mut();
        pixels.fill(0x0841);
        let color = if state.latched || state.held.is_some() {
            0x4fe8
        } else {
            0x2945
        };
        for row in pixels.chunks_exact_mut(WIDTH).skip(112).take(96) {
            row[128..352].fill(color);
        }
    }

    fn audio(state: &mut Oscillator, block: AudioBlock<'_>) {
        if SOUNDING.load(Relaxed) {
            for sample in block.left.iter_mut() {
                *sample = 0.15 * (4.0 * (state.phase - 0.5).abs() - 1.0);
                state.phase += state.increment;
                if state.phase >= 1.0 {
                    state.phase -= 1.0;
                }
            }
        } else {
            block.left.fill(0.0);
        }
        block.right.copy_from_slice(block.left);
    }
}

vibefm::firmware!(Tone);

#[cfg(test)]
mod tests {
    use super::*;
    use vibefm::Encoder;

    #[derive(Default)]
    struct Outputs {
        gate: bool,
    }

    impl ControlHost for Outputs {
        fn set_gate(&mut self, high: bool) {
            self.gate = high;
        }
        fn set_cv(&mut self, _: f32) {}
        fn set_encoder(&mut self, _: Encoder, _: f32, _: bool) {}
    }

    #[test]
    fn f1_latches_the_gate_and_fills_both_channels() {
        let mut host = Outputs::default();
        let (mut control, mut audio) = Tone::init(44_100.0, &mut host);
        let press = Event::Button {
            button: Button::F1,
            down: true,
        };
        let mut left = [0.0; 17];
        let mut right = [0.0; 17];
        Tone::event(&mut control, &mut host, press);
        assert!(host.gate);
        Tone::audio(
            &mut audio,
            AudioBlock {
                input: None,
                left: &mut left,
                right: &mut right,
            },
        );
        assert!(left.iter().any(|sample| *sample != 0.0));
        assert_eq!(left, right);
        Tone::event(&mut control, &mut host, press);
        assert!(!host.gate);
        Tone::audio(
            &mut audio,
            AudioBlock {
                input: None,
                left: &mut left,
                right: &mut right,
            },
        );
        assert_eq!(left, [0.0; 17]);
        assert_eq!(left, right);
    }
}

#[cfg(all(target_arch = "wasm32", not(test)))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
