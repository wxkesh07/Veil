use veil_core::{Packet, check_receipt, file_receipt};

#[test]
fn receipts_must_match_the_exchange() {
    let digest = [7; 32];
    assert!(check_receipt(Packet::Message("received".into()), None).is_ok());
    assert!(check_receipt(Packet::Message("failed".into()), None).is_err());
    assert!(check_receipt(Packet::Cancel, None).is_err());
    assert!(check_receipt(Packet::Message(file_receipt(&digest)), Some(&digest)).is_ok());
    assert!(check_receipt(Packet::Message(file_receipt(&[8; 32])), Some(&digest)).is_err());
    assert!(check_receipt(Packet::Message("file verified".into()), Some(&digest)).is_err());
    assert!(check_receipt(Packet::Message(file_receipt(&digest)), None).is_err());
}
