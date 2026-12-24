#[allow(warnings)]
#[path = "../src/subsystems/ai_embed_dot.rs"]
mod target;

#[test]
fn test_dot_i8() {
    let a = [1, 2, 3];
    let b = [4, 5, 6];
    assert!(target::dot_i8(&a, &b) == 32);
}

#[test]
fn test_dot_i8_safe() {
    let a = [1, 2, 3];
    let b = [4, 5, 6];
    assert!(target::dot_i8_safe(&a, &b) == Some(32));
}

#[test]
fn test_dot_i8_unsafe() {
    let a = [1, 2, 3];
    let b = [4, 5, 6];
    unsafe {
        assert!(target::dot_i8_unsafe(&a, &b) == 32);
    }
}
