//! Copy the host position for one audio block. Never retain a host pointer.

/// The host timeline at the first frame of this block. All positions count
/// quarter notes. BPM can be zero if the host supplies only play state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transport {
    pub playing: bool,
    pub bpm: f32,
    pub beat: f64,
    pub bar_start: f64,
    pub signature: (i32, i32),
    pub loop_range: Option<(f64, f64)>,
}

#[cfg(any(test, all(target_arch = "wasm32", target_os = "unknown")))]
pub(crate) mod wire {
    use super::Transport;

    // Only the original 64-byte prefix is readable. SDK 31 appends a
    // separate area for requests made on the control flow.
    #[repr(C)]
    #[derive(Default)]
    pub(crate) struct Position {
        pub has: i32,
        playing: i32,
        bpm: f32,
        numerator: i32,
        denominator: i32,
        beat: f64,
        bar_start: f64,
        looping: i32,
        loop_start: f64,
        loop_end: f64,
    }

    #[cfg(target_arch = "wasm32")]
    const _: () = {
        use core::mem::offset_of;
        assert!(size_of::<Position>() == 64 && align_of::<Position>() == 8);
        assert!(offset_of!(Position, beat) == 24);
        assert!(offset_of!(Position, looping) == 40);
        assert!(offset_of!(Position, loop_start) == 48);
        assert!(offset_of!(Position, loop_end) == 56);
    };

    impl Position {
        pub(crate) fn snapshot(&self) -> Option<Transport> {
            (self.has != 0).then_some(Transport {
                playing: self.playing != 0,
                bpm: self.bpm,
                beat: self.beat,
                bar_start: self.bar_start,
                signature: (self.numerator, self.denominator),
                loop_range: (self.looping != 0).then_some((self.loop_start, self.loop_end)),
            })
        }
    }

    #[test]
    fn absence_is_distinct_from_a_stopped_session() {
        let mut raw = Position {
            beat: 9.125,
            bpm: 125.5,
            looping: 1,
            loop_start: 8.0,
            loop_end: 12.0,
            ..Position::default()
        };
        assert_eq!(raw.snapshot(), None);
        raw.has = 1;
        let position = raw.snapshot().expect("host position");
        assert!(!position.playing);
        assert_eq!(position.bpm, 125.5);
        assert_eq!(position.beat, 9.125);
        assert_eq!(position.loop_range, Some((8.0, 12.0)));
    }
}
