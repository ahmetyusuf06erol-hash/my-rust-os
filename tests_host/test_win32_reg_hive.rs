#[allow(warnings)]
#[path = "../src/subsystems/win32_reg_hive.rs"]
mod target;

use target::RegistryRootHive;

#[test]
fn test_from_u64() {
    assert!(RegistryRootHive::from_u64(0x80000000) == RegistryRootHive::Hklm);
    assert!(RegistryRootHive::from_u64(0x80000001) == RegistryRootHive::Hkcu);
    assert!(RegistryRootHive::from_u64(0x80000002) == RegistryRootHive::Hkcr);
    assert!(RegistryRootHive::from_u64(0x80000003) == RegistryRootHive::Hku);
    assert!(RegistryRootHive::from_u64(0x80000004) == RegistryRootHive::FromHandle(0x80000004));
}

#[test]
fn test_to_u64() {
    assert!(RegistryRootHive::Hklm.to_u64() == 0x80000000);
    assert!(RegistryRootHive::Hkcu.to_u64() == 0x80000001);
    assert!(RegistryRootHive::Hkcr.to_u64() == 0x80000002);
    assert!(RegistryRootHive::Hku.to_u64() == 0x80000003);
    assert!(RegistryRootHive::FromHandle(0x80000004).to_u64() == 0x80000004);
}
