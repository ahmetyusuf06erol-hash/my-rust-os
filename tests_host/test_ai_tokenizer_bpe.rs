#[allow(warnings)]
#[path = "../src/subsystems/ai_tokenizer_bpe.rs"]
mod target;

use target::BpeTokenId;

#[test]
fn test_special_token_ids() {
    assert!(BpeTokenId::BOS.is_special_token());
    assert!(BpeTokenId::EOS.is_special_token());
    assert!(BpeTokenId::PAD.is_special_token());
    assert!(BpeTokenId::UNK.is_special_token());
}

#[test]
fn test_non_special_token_id() {
    let token_id = BpeTokenId::new(4);
    assert!(!token_id.is_special_token());
}

#[test]
fn test_get_id() {
    assert_eq!(BpeTokenId::BOS.get_id(), 0);
    assert_eq!(BpeTokenId::EOS.get_id(), 1);
    assert_eq!(BpeTokenId::PAD.get_id(), 2);
    assert_eq!(BpeTokenId::UNK.get_id(), 3);
    assert_eq!(BpeTokenId::new(4).get_id(), 4);
}
