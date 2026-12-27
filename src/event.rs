/// The event record from `vibe.h`. Unknown event kinds retain every field.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawEvent {
    pub kind: u8,
    pub id: u8,
    pub down: u8,
    pub midi: [u8; 3],
    pub value: f32,
}

const _: () = assert!(size_of::<RawEvent>() == 12);
const _: () = assert!(align_of::<RawEvent>() == 4);
const _: () = assert!(core::mem::offset_of!(RawEvent, value) == 8);

/// SDK button ID. Additional buttons keep their original numeric ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Button(pub u8);

impl Button {
    pub const F1: Self = Self(0);
    pub const F2: Self = Self(1);
    pub const F3: Self = Self(2);
    pub const F4: Self = Self(3);
    pub const F5: Self = Self(4);
    pub const F6: Self = Self(5);
    pub const SHIFT: Self = Self(6);
    pub const OCT_DOWN: Self = Self(7);
    pub const OCT_UP: Self = Self(8);
    pub const ENTER: Self = Self(9);
    pub const K1: Self = Self(10);
    pub const K2: Self = Self(11);
    pub const K3: Self = Self(12);
    pub const K4: Self = Self(13);
    pub const K5: Self = Self(14);
    pub const K6: Self = Self(15);
    pub const RETURN: Self = Self(16);
    pub const HOME: Self = Self(17);
    pub const LEFT: Self = Self(18);
    pub const MENU: Self = Self(19);
    pub const RIGHT: Self = Self(20);
    pub const REC: Self = Self(21);
    pub const STOP: Self = Self(22);
    pub const PLAY: Self = Self(23);
    pub const DATA_PUSH: Self = Self(24);
}

/// SDK encoder ID. The four numbered encoders have IDs 0 through 3.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Encoder(pub u8);

impl Encoder {
    pub const ONE: Self = Self(0);
    pub const TWO: Self = Self(1);
    pub const THREE: Self = Self(2);
    pub const FOUR: Self = Self(3);
    pub const A: Self = Self(4);
    pub const B: Self = Self(5);
    pub const DATA: Self = Self(6);
}

/// Origin of a translated note. Hosts may add further sources.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoteSource(pub u8);

impl NoteSource {
    pub const KEYS: Self = Self(0);
    pub const PADS: Self = Self(1);
    pub const MIDI: Self = Self(2);
    pub const HOST: Self = Self(3);
}

/// Contact phases on the 480 x 320 screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Touch {
    Down,
    Move,
    Up,
}

fn touch(raw: RawEvent) -> Event {
    let phase = match raw.id {
        0 => Touch::Down,
        1 => Touch::Move,
        2 => Touch::Up,
        _ => return Event::Other(raw),
    };
    // The SDK packs a row and a nine-bit column into an integer float.
    // Check the range before converting, then reject fractions and row padding.
    if !(0.0..163_840.0).contains(&raw.value) {
        return Event::Other(raw);
    }
    let packed = raw.value as u32;
    let x = u16::try_from(packed % 512).expect("nine bits");
    let y = u16::try_from(packed / 512).expect("screen row");
    if packed as f32 != raw.value || usize::from(x) >= crate::WIDTH {
        return Event::Other(raw);
    }
    Event::Touch { phase, x, y }
}

/// Instrument input. Encoder deltas retain fractional detents and note
/// velocities use the SDK's 0–1 scale.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Pad {
        id: u8,
        down: bool,
        velocity: f32,
    },
    Key {
        id: u8,
        down: bool,
        velocity: f32,
    },
    Button {
        button: Button,
        down: bool,
    },
    Encoder {
        encoder: Encoder,
        delta: f32,
    },
    Midi([u8; 3]),
    Playing(bool),
    Tempo(f32),
    Note {
        note: u8,
        down: bool,
        velocity: f32,
        channel: u8,
        source: NoteSource,
    },
    /// The SDK captured SHIFT for its own browser. Do not commit a selection.
    ShiftCancelled,
    /// Display coordinates in native pixels.
    Touch {
        phase: Touch,
        x: u16,
        y: u16,
    },
    /// Finish saving synchronously before returning to the host.
    Save,
    /// A further SDK event, available to instrument code by its wire fields.
    Other(RawEvent),
}

impl From<RawEvent> for Event {
    fn from(raw: RawEvent) -> Self {
        let RawEvent {
            kind,
            id,
            down,
            midi,
            value,
        } = raw;
        let down = down != 0;
        match kind {
            1 => Self::Pad {
                id,
                down,
                velocity: value,
            },
            2 => Self::Key {
                id,
                down,
                velocity: value,
            },
            3 if id == Button::SHIFT.0 && !down && value == -1.0 => Self::ShiftCancelled,
            3 => Self::Button {
                button: Button(id),
                down,
            },
            4 => Self::Encoder {
                encoder: Encoder(id),
                delta: value,
            },
            5 => Self::Midi(midi),
            8 if id == 0 => Self::Playing(down),
            8 if id == 1 => Self::Tempo(value),
            9 => Self::Note {
                note: id,
                down,
                velocity: value,
                channel: midi[0],
                source: NoteSource(midi[1]),
            },
            16 => touch(raw),
            18 => Self::Save,
            _ => Self::Other(raw),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_handoff_does_not_commit_the_picker() {
        let mut raw = RawEvent {
            kind: 3,
            id: Button::SHIFT.0,
            down: 0,
            midi: [0; 3],
            value: -1.0,
        };
        assert_eq!(Event::from(raw), Event::ShiftCancelled);
        raw.value = 0.0;
        assert_eq!(
            Event::from(raw),
            Event::Button {
                button: Button::SHIFT,
                down: false
            }
        );
        raw.kind = 18;
        raw.id = 0;
        assert_eq!(Event::from(raw), Event::Save);
    }

    #[test]
    fn touch_checks_coordinates_and_retains_unknown_events() {
        let mut raw = RawEvent {
            kind: 16,
            id: 2,
            down: 0,
            midi: [0; 3],
            value: 319.0 * 512.0 + 479.0,
        };
        assert_eq!(
            Event::from(raw),
            Event::Touch {
                phase: Touch::Up,
                x: 479,
                y: 319
            }
        );
        for value in [-1.0, 0.5, 480.0, 163_840.0, f32::INFINITY] {
            raw.value = value;
            assert_eq!(Event::from(raw), Event::Other(raw));
        }
        raw.id = 3;
        raw.value = 0.0;
        assert_eq!(Event::from(raw), Event::Other(raw));
    }

    #[test]
    fn translated_notes_and_unknown_transport() {
        let record = RawEvent {
            kind: 9,
            id: 60,
            down: 1,
            midi: [3, 2, 0],
            value: 0.75,
        };
        assert_eq!(
            Event::from(record),
            Event::Note {
                note: 60,
                down: true,
                velocity: 0.75,
                channel: 3,
                source: NoteSource::MIDI
            }
        );
        let future = RawEvent {
            kind: 8,
            id: 42,
            ..record
        };
        assert_eq!(Event::from(future), Event::Other(future));
    }
}
