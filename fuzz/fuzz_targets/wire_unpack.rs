//! Reading the stream of objects that a peer sends.
//!
//! It must never panic, and a stream that is accepted has one reading:
//! packing the objects again gives the same bytes.
#![no_main]

use libfuzzer_sys::fuzz_target;
use publet_net::wire::{pack, unpack};

fuzz_target!(|bytes: &[u8]| {
    if let Ok(objects) = unpack(bytes) {
        assert_eq!(pack(&objects), bytes, "a stream with two readings");
    }
});
