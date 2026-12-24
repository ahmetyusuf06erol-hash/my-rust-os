pub const PIC1_CMD: u16 = 0x20;
pub const PIC1_DATA: u16 = 0x21;
pub const PIC2_CMD: u16 = 0xA0;
pub const PIC2_DATA: u16 = 0xA1;
pub const PIC_EOI: u8 = 0x20;
pub const IRQ_OFFSET_MASTER: u8 = 0x20;
pub const IRQ_OFFSET_SLAVE: u8 = 0x28;

pub struct PicMask {
    pub master: u8,
    pub slave: u8,
}

impl PicMask {
    pub const fn new_all_masked() -> Self {
        PicMask {
            master: 0xFF,
            slave: 0xFF,
        }
    }

    pub fn unmask_irq(&mut self, irq: u8) {
        if irq < 8 {
            self.master &= !(1 << irq);
        } else {
            self.slave &= !(1 << (irq - 8));
        }
    }

    pub fn mask_irq(&mut self, irq: u8) {
        if irq < 8 {
            self.master |= 1 << irq;
        } else {
            self.slave |= 1 << (irq - 8);
        }
    }

    pub fn is_unmasked(&self, irq: u8) -> bool {
        if irq < 8 {
            self.master & (1 << irq) == 0
        } else {
            self.slave & (1 << (irq - 8)) == 0
        }
    }
}
