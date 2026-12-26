//! The object stream format, over many random streams.
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use publet_net::wire::{WireError, pack, unpack};

fn objects() -> impl Strategy<Value = Vec<Vec<u8>>> {
    prop::collection::vec(prop::collection::vec(any::<u8>(), 0..64), 0..8)
}

proptest! {
    // covers: wire::pack, wire::unpack
    #[test]
    fn what_was_packed_is_unpacked(objects in objects()) {
        prop_assert_eq!(unpack(&pack(&objects)).unwrap(), objects);
    }

    // covers: wire::unpack
    #[test]
    fn a_stream_has_one_reading(bytes in prop::collection::vec(prop_oneof![4 => Just(0u8), 1 => any::<u8>()], 0..64)) {
        if let Ok(objects) = unpack(&bytes) {
            prop_assert_eq!(pack(&objects), bytes);
        }
    }

    // covers: wire::unpack, WireError
    #[test]
    fn a_stream_cut_inside_a_frame_is_refused(
        objects in objects(),
        last in prop::collection::vec(any::<u8>(), 0..64),
        cut in any::<prop::sample::Index>(),
    ) {
        let whole = pack(&objects);
        let frame = pack(&[last]);
        let kept = 1 + cut.index(frame.len() - 1);
        let stream = [whole.as_slice(), frame.get(..kept).unwrap()].concat();
        let refused = matches!(unpack(&stream), Err(WireError::Truncated { .. }));
        prop_assert!(refused);
    }
}
