#[allow(warnings)]
#[path = "../src/subsystems/ai_softmax_q16.rs"]
mod target;

#[test]
fn test_argmax_i32() {
    let scores = vec![10, 20, 15];
    assert!(target::argmax_i32(&scores) == Some(1));
}

#[test]
fn test_argmax_i32_empty() {
    let scores: Vec<i32> = vec![];
    assert!(target::argmax_i32(&scores) == None);
}
