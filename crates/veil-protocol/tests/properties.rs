use proptest::prelude::*;
use veil_protocol::{Hello, Reply};

proptest! {
    #[test]
    fn arbitrary_wire_bytes_parse_without_panic(data in proptest::collection::vec(any::<u8>(),0..8192)) {
        if let Ok(hello)=serde_json::from_slice::<Hello>(&data) {
            let encoded=serde_json::to_vec(&hello).unwrap();
            prop_assert!(serde_json::from_slice::<Hello>(&encoded).is_ok());
        }
        if let Ok(reply)=serde_json::from_slice::<Reply>(&data) {
            let encoded=serde_json::to_vec(&reply).unwrap();
            prop_assert!(serde_json::from_slice::<Reply>(&encoded).is_ok());
        }
    }
}
