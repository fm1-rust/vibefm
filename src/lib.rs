//! Rust instrument callbacks for the VIBE FM SDK.
#![no_std]

mod event;
mod framebuffer;
mod host;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[doc(hidden)]
pub mod runtime;
mod transport;

pub use event::{Button, Encoder, Event, NoteSource, RawEvent, Touch};
pub use framebuffer::{Framebuffer, HEIGHT, PIXELS, WIDTH};
pub use host::{ControlHost, NoteMode};
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use runtime::AudioOut;
pub use transport::Transport;

/// Maximum frames per SDK callback. The host chooses the size of each block.
pub const MAX_BLOCK: usize = 256;

/// The first mono input (when enabled) and two planar stereo output channels.
/// All present slices have the same length. Fill both outputs on every call.
#[derive(Debug)]
pub struct AudioBlock<'a> {
    pub input: Option<&'a [f32]>,
    pub left: &'a mut [f32],
    pub right: &'a mut [f32],
}

/// One VIBE firmware instance. Register the implementation with [`firmware!`].
///
/// Initialization finishes before the host starts delivering callbacks.
/// Events and drawing share the control state. The audio callback may run on
/// another thread at the same time. Use atomics or a bounded single-producer,
/// single-consumer queue for data the two flows need to exchange.
pub trait Firmware {
    /// State owned by the event and draw callbacks.
    type Control: Send + 'static;
    /// State owned by the audio callback.
    type Audio: Send + 'static;

    /// Select which inputs the SDK translates into note events.
    const NOTES: NoteMode = NoteMode::Raw;

    /// Construct both states at the sample rate supplied by the host.
    fn init(sample_rate: f32, host: &mut impl ControlHost) -> (Self::Control, Self::Audio);
    /// Handle a control or host event.
    fn event(state: &mut Self::Control, host: &mut impl ControlHost, event: Event);
    /// Paint one full frame and update any encoder indicators.
    fn draw(state: &mut Self::Control, host: &mut impl ControlHost, frame: Framebuffer<'_>);
    /// Render one audio block. This callback must be bounded and nonblocking.
    fn audio(state: &mut Self::Audio, block: AudioBlock<'_>);
}

/// Direct access to both state slots for large instruments. Use this in
/// place of [`Firmware`] when startup must reclaim the previous instances
/// before building replacements. Events retain every wire field.
///
/// MIDI, CV, and gate belong to the audio flow in this mode. The control
/// host's CV and gate setters have no effect. The simpler [`Firmware`]
/// interface keeps its original control-side outputs.
pub trait InPlace {
    /// State owned by the serialized event and drawing callbacks.
    type Control: Send + 'static;
    /// State owned exclusively by the audio callback after startup.
    type Audio: Send + 'static;
    /// Select SDK note translation at startup.
    const NOTES: NoteMode = NoteMode::Raw;

    #[doc(hidden)]
    const AUDIO_OUTPUTS: bool = true;

    /// Initialize the two slots, disposing of the previous states as needed.
    ///
    /// # Safety
    /// Called exclusively by the SDK with both callbacks quiescent. The
    /// slots must be the same pair across all invocations for this instance.
    unsafe fn start(
        rate: f32,
        host: &mut impl ControlHost,
        control: &mut Option<Self::Control>,
        audio: &mut Option<Self::Audio>,
    );

    /// Handle a wire event. Use Event::from for typed decoding.
    fn on_event(state: &mut Self::Control, host: &mut impl ControlHost, raw: RawEvent);
    /// Update the screen and front panel.
    fn on_draw(state: &mut Self::Control, host: &mut impl ControlHost, frame: Framebuffer<'_>);
    /// Render one block without blocking. Position is absent on a free clock.
    fn render(state: &mut Self::Audio, block: AudioBlock<'_>, position: Option<Transport>);
}

#[doc(hidden)]
pub struct Adapter<F>(core::marker::PhantomData<F>);

impl<F: Firmware> InPlace for Adapter<F> {
    type Control = F::Control;
    type Audio = F::Audio;
    const NOTES: NoteMode = F::NOTES;
    const AUDIO_OUTPUTS: bool = false;

    unsafe fn start(
        rate: f32,
        host: &mut impl ControlHost,
        control: &mut Option<F::Control>,
        audio: &mut Option<F::Audio>,
    ) {
        let (new_control, new_audio) = F::init(rate, host);
        *control = Some(new_control);
        *audio = Some(new_audio);
    }

    fn on_event(state: &mut F::Control, host: &mut impl ControlHost, raw: RawEvent) {
        F::event(state, host, raw.into());
    }

    fn on_draw(state: &mut F::Control, host: &mut impl ControlHost, frame: Framebuffer<'_>) {
        F::draw(state, host, frame);
    }

    fn render(state: &mut F::Audio, block: AudioBlock<'_>, _: Option<Transport>) {
        F::audio(state, block);
    }
}

/// Export the four SDK callbacks and declare parallel audio for a firmware.
///
/// Invoke once in the final instrument crate. The C SDK owns the host-facing
/// Wasm exports, input translation, framebuffer and audio buffers.
#[macro_export]
macro_rules! firmware {
    (in_place $firmware:ty) => {
        // Also check registration when compiling the instrument for native tests.
        const _: () = {
            fn registered<F: $crate::InPlace>() {}
            let _ = registered::<$firmware>;
        };
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        const _: () = {
            static mut CONTROL: ::core::option::Option<<$firmware as $crate::InPlace>::Control> =
                ::core::option::Option::None;
            static mut AUDIO: ::core::option::Option<<$firmware as $crate::InPlace>::Audio> =
                ::core::option::Option::None;

            #[unsafe(no_mangle)]
            extern "C" fn vibe_on_flows() -> i32 {
                2
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn vibe_on_init(rate: f32) {
                // SAFETY: initialization is exclusive across both flows.
                unsafe {
                    $crate::runtime::init::<$firmware>(&raw mut CONTROL, &raw mut AUDIO, rate)
                }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn vibe_on_event(event: *const $crate::RawEvent) {
                // SAFETY: the SDK supplies a live event on the serialized control flow.
                unsafe { $crate::runtime::event::<$firmware>(&raw mut CONTROL, event) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn vibe_on_draw(pixels: *mut u16) {
                // SAFETY: the SDK lends its framebuffer to this control callback.
                unsafe { $crate::runtime::draw::<$firmware>(&raw mut CONTROL, pixels) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn vibe_on_audio(
                input: *const f32,
                left: *mut f32,
                right: *mut f32,
                frames: i32,
            ) {
                // SAFETY: the SDK lends its distinct channel buffers to the audio flow.
                unsafe {
                    $crate::runtime::audio::<$firmware>(&raw mut AUDIO, input, left, right, frames)
                }
            }
        };
    };
    ($firmware:ty) => {
        $crate::firmware!(in_place $crate::Adapter<$firmware>);
    };
}
