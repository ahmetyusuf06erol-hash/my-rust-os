#[allow(warnings)]
#[path = "../src/subsystems/ole_variant.rs"]
mod target;

use target::Vt;

#[test]
fn test_is_numeric() {
    assert!(Vt::VtI4.is_numeric());
    assert!(Vt::VtI8.is_numeric());
    assert!(!Vt::VtBool.is_numeric());
    assert!(!Vt::VtBstr.is_numeric());
}

#[test]
fn test_to_string() {
    assert_eq!(Vt::VtEmpty.to_string(), "Empty");
    assert_eq!(Vt::VtI4.to_string(), "I4");
    assert_eq!(Vt::VtI8.to_string(), "I8");
    assert_eq!(Vt::VtBool.to_string(), "Bool");
    assert_eq!(Vt::VtBstr.to_string(), "Bstr");
}

#[test]
fn test_size() {
    assert_eq!(Vt::VtEmpty.size(), 0);
    assert_eq!(Vt::VtI4.size(), 4);
    assert_eq!(Vt::VtI8.size(), 8);
    assert_eq!(Vt::VtBool.size(), 1);
    assert_eq!(Vt::VtBstr.size(), 0);
}

#[test]
fn test_is_string() {
    assert!(!Vt::VtEmpty.is_string());
    assert!(!Vt::VtI4.is_string());
    assert!(!Vt::VtI8.is_string());
    assert!(!Vt::VtBool.is_string());
    assert!(Vt::VtBstr.is_string());
}
