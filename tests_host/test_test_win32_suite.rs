#[allow(warnings)]
#[path = "../src/subsystems/test_win32_suite.rs"]
mod target;

#[test]
fn test_is_valid_handle() {
    assert!(target::is_valid_handle(0) == false);
    assert!(target::is_valid_handle(1) == false);
    assert!(target::is_valid_handle(2) == false);
    assert!(target::is_valid_handle(3) == true);
    assert!(target::is_valid_handle(10) == false);
    assert!(target::is_valid_handle(11) == true);
}

#[test]
fn test_handle_to_string() {
    unsafe {
        assert!(target::handle_to_string(1) == "STDIN");
        assert!(target::handle_to_string(2) == "STDOUT");
        assert!(target::handle_to_string(3) == "STDERR");
        assert!(target::handle_to_string(4) == "UNKNOWN");
    }
}

#[test]
fn test_string_to_handle() {
    unsafe {
        assert!(target::string_to_handle("STDIN") == 1);
        assert!(target::string_to_handle("STDOUT") == 2);
        assert!(target::string_to_handle("STDERR") == 3);
        assert!(target::string_to_handle("UNKNOWN") == 0);
    }
}
