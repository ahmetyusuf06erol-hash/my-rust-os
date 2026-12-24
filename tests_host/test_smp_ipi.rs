#[allow(warnings)]
#[path = "../src/subsystems/smp_ipi.rs"]
mod target;

#[test]
fn test_ipi_constants() {
    assert!(target::IPI_RESCHED == 0);
    assert!(target::IPI_TLB_SHOOTDOWN == 1);
    assert!(target::IPI_HALT == 2);
}

#[test]
fn test_ipi_name() {
    assert!(target::ipi_name[0] == "Reschedule");
    assert!(target::ipi_name[1] == "TLB Shootdown");
    assert!(target::ipi_name[2] == "Halt");
}
