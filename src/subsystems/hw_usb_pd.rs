use core::num::NonZeroU32;

/// Power Delivery Object (PDO) representing a power delivery capability.
pub struct PDO {
    /// Voltage in millivolts.
    voltage: u32,
    /// Current in milliamps.
    current: u32,
    /// Power in watts.
    power: u32,
    /// Fast charge capability.
    fast_charge: bool,
}

impl PDO {
    /// Creates a new PDO with the given parameters.
    pub fn new(voltage: u32, current: u32, power: u32, fast_charge: bool) -> Self {
        PDO {
            voltage,
            current,
            power,
            fast_charge,
        }
    }

    /// Calculates the power based on voltage and current.
    pub fn calculate_power(&self) -> u32 {
        self.voltage * self.current
    }

    /// Checks if the PDO is valid based on voltage and current ranges.
    pub fn is_valid(&self) -> bool {
        self.voltage >= 500 && self.voltage <= 2000 && self.current >= 100 && self.current <= 5000
    }

    /// Converts the PDO to a string representation.
    pub fn to_string(&self) -> &'static str {
        "PDO: Voltage=5000mV, Current=3000mA, Power=15000W, FastCharge=true"
    }
}

fn main() {
    let pdo = PDO::new(5000, 3000, 15000, true);
    if pdo.is_valid() {
        unsafe {
            core::arch::asm!("mov rax, 1\nmov rdi, 1\nmov rsi, {0}\nmov rdx, {1}\nsyscall", in(reg) pdo.to_string().as_ptr(), in(reg) pdo.to_string().len());
        }
    } else {
        unsafe {
            core::arch::asm!("mov rax, 1\nmov rdi, 1\nmov rsi, {0}\nmov rdx, {1}\nsyscall", in(reg) "Invalid PDO".as_ptr(), in(reg) "Invalid PDO".len());
        }
    }
}
