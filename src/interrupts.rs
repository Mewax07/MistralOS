#[repr(C, packed)]
struct IdtDescriptor {
    limit: u16,
    base: u64,
}

extern "C" {
    static mut idt: u8;
    static default_isr: u8;
    static isr80: u8;
}

pub fn init() {
    unsafe {
        for index in 0..256 {
            write_gate(index, &default_isr as *const u8 as u64, 0x8E);
        }
        write_gate(128, &isr80 as *const u8 as u64, 0xEE);
        let descriptor = IdtDescriptor {
            limit: 4095,
            base: core::ptr::addr_of!(idt) as u64,
        };
        core::arch::asm!("lidt [{}]", in(reg) &descriptor, options(nostack));
    }
}

unsafe fn write_gate(index: usize, offset: u64, flags: u8) {
    let gate = (core::ptr::addr_of!(idt) as *mut u8).add(index * 16);
    core::ptr::write_volatile(gate as *mut u16, offset as u16);
    core::ptr::write_volatile(gate.add(2) as *mut u16, 0x08);
    core::ptr::write_volatile(gate.add(4), 0);
    core::ptr::write_volatile(gate.add(5), flags);
    core::ptr::write_volatile(gate.add(6) as *mut u16, (offset >> 16) as u16);
    core::ptr::write_volatile(gate.add(8) as *mut u32, (offset >> 32) as u32);
    core::ptr::write_volatile(gate.add(12) as *mut u32, 0);
}
