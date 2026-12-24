#![allow(dead_code)]
// Auto-extracted from C:\Users\Ahmet\Desktop\ReactOS-0.4.16-i386\reactos\inf\*.inf

#[derive(Copy, Clone)]
pub struct RosInfRule {
    pub vendor: u16,
    pub device_or_cc: u16,
    pub class_hi: u8,
    pub sys_driver: &'static str,
    pub inf_file: &'static str,
}

pub const ROS_INF_RULES: [RosInfRule; 64] = [
    RosInfRule { vendor: 0x13F6, device_or_cc: 0x0111, class_hi: 0xFF, sys_driver: "cmipci.sys", inf_file: "CM8738-x32.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x7195, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x2415, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x2425, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x2445, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x2485, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x24C5, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x24D5, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x266E, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x27DE, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x25A6, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x2698, class_hi: 0xFF, sys_driver: "ac97.sys", inf_file: "ac97.inf" },
    RosInfRule { vendor: 0x1234, device_or_cc: 0x1111, class_hi: 0xFF, sys_driver: "bochsmp.sys", inf_file: "bochsmp.inf" },
    RosInfRule { vendor: 0xFFFF, device_or_cc: 0x0000, class_hi: 0x00, sys_driver: "vgapnp.sys", inf_file: "display.inf" },
    RosInfRule { vendor: 0xFFFF, device_or_cc: 0x0001, class_hi: 0x00, sys_driver: "vgapnp.sys", inf_file: "display.inf" },
    RosInfRule { vendor: 0xFFFF, device_or_cc: 0x0300, class_hi: 0x03, sys_driver: "vgapnp.sys", inf_file: "display.inf" },
    RosInfRule { vendor: 0xFFFF, device_or_cc: 0x0301, class_hi: 0x03, sys_driver: "vgapnp.sys", inf_file: "display.inf" },
    RosInfRule { vendor: 0xFFFF, device_or_cc: 0x0403, class_hi: 0x04, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x2668, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x9D70, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x9D71, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x5A98, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x3198, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x02C8, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x4DC8, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0xA0C8, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x51C8, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x51CC, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x54C8, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x51CA, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x7E28, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0x7728, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0xA828, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0xD328, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0xE328, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x8086, device_or_cc: 0xE428, class_hi: 0xFF, sys_driver: "hdaudbus.sys", inf_file: "hdaudbus.inf" },
    RosInfRule { vendor: 0x1191, device_or_cc: 0x0005, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1191, device_or_cc: 0x0006, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1191, device_or_cc: 0x0007, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1191, device_or_cc: 0x0008, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1191, device_or_cc: 0x0009, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x10B9, device_or_cc: 0x5289, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x10B9, device_or_cc: 0x5288, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x10B9, device_or_cc: 0x5287, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x10B9, device_or_cc: 0x5281, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x10B9, device_or_cc: 0x5229, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1022, device_or_cc: 0x7401, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1022, device_or_cc: 0x7409, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1022, device_or_cc: 0x7411, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1022, device_or_cc: 0x7441, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1022, device_or_cc: 0x7469, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1022, device_or_cc: 0x209A, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x4349, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x4369, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x4376, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x436E, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x4379, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x437A, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x438C, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x4380, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x439C, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x4390, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1002, device_or_cc: 0x4391, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
    RosInfRule { vendor: 0x1103, device_or_cc: 0x0004, class_hi: 0xFF, sys_driver: "atapi.sys", inf_file: "hdc.inf" },
];

pub fn match_reactos_inf(vendor: u16, device: u16, class_code: u8, subclass: u8) -> (&'static str, &'static str) {
    for r in &ROS_INF_RULES {
        if r.vendor == vendor && r.device_or_cc == device {
            return (r.sys_driver, r.inf_file);
        }
    }
    let cc = ((class_code as u16) << 8) | (subclass as u16);
    for r in &ROS_INF_RULES {
        if r.vendor == 0xFFFF && (r.device_or_cc == cc || r.class_hi == class_code) {
            return (r.sys_driver, r.inf_file);
        }
    }
    match class_code {
        0x01 => ("uniata.sys", "hdc.inf"),
        0x02 => ("ndis.sys", "netisa.inf"),
        0x03 => ("vbemp.sys", "display.inf"),
        0x04 => ("hdaudbus.sys", "hdaudbus.inf"),
        0x06 => ("pci.sys", "machine.inf"),
        0x0C => ("usbohci.sys", "usbport.inf"),
        _ => ("acpi.sys", "acpi.inf"),
    }
}
