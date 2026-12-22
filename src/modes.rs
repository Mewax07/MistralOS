#[cfg(target_os = "none")]
const KERNEL_CODE: u64 = 0x00AF_9A00_0000_FFFF;
#[cfg(target_os = "none")]
const KERNEL_DATA: u64 = 0x00CF_9200_0000_FFFF;
#[cfg(target_os = "none")]
const USER_CODE: u64 = 0x00AF_FA00_0000_FFFF;
#[cfg(target_os = "none")]
const USER_DATA: u64 = 0x00CF_F200_0000_FFFF;
#[cfg(target_os = "none")]
const INTERRUPT_STACK_SIZE: usize = 64 * 1024;

#[cfg(target_os = "none")]
#[repr(C, align(8))]
struct Gdt([u64; 7]);

#[cfg(target_os = "none")]
#[repr(C, packed)]
struct Tss {
    reserved: u32,
    rsp0: u64,
    rsp1: u64,
    rsp2: u64,
    ist: [u64; 7],
    reserved2: u64,
    reserved3: u64,
    reserved4: u16,
    iomap_base: u16,
}

#[cfg(target_os = "none")]
#[repr(align(16))]
struct AlignedTss(Tss);

#[cfg(target_os = "none")]
#[repr(align(16))]
struct InterruptStack([u8; INTERRUPT_STACK_SIZE]);

#[cfg(target_os = "none")]
#[repr(C, packed)]
struct Gdtr {
    limit: u16,
    base: u64,
}

#[cfg(target_os = "none")]
static mut GDT: Gdt = Gdt([0; 7]);
#[cfg(target_os = "none")]
static mut TSS: AlignedTss = AlignedTss(Tss {
    reserved: 0,
    rsp0: 0,
    rsp1: 0,
    rsp2: 0,
    ist: [0; 7],
    reserved2: 0,
    reserved3: 0,
    reserved4: 0,
    iomap_base: 104,
});
#[cfg(target_os = "none")]
static mut INTERRUPT_STACK: InterruptStack = InterruptStack([0; INTERRUPT_STACK_SIZE]);

#[cfg(target_os = "none")]
extern "C" {
    fn enter_user_mode();
}

pub fn init() {
    #[cfg(target_os = "none")]
    unsafe {
        init_tables();
    }
}

pub fn enter() {
    #[cfg(target_os = "none")]
    unsafe {
        enter_user_mode();
    }
}

#[cfg(target_os = "none")]
unsafe fn init_tables() {
    let tss = core::ptr::addr_of_mut!(TSS);
    let stack = core::ptr::addr_of_mut!(INTERRUPT_STACK);
    let stack_top = core::ptr::addr_of_mut!((*stack).0) as u64 + INTERRUPT_STACK_SIZE as u64;
    core::ptr::addr_of_mut!((*tss).0.rsp0).write_unaligned(stack_top);

    let tss_base = core::ptr::addr_of!(TSS) as u64;
    let tss_limit = core::mem::size_of::<Tss>() as u64 - 1;
    let descriptor = tss_descriptor(tss_base, tss_limit);
    let gdt = core::ptr::addr_of_mut!(GDT);
    (*gdt).0[1] = KERNEL_CODE;
    (*gdt).0[2] = KERNEL_DATA;
    (*gdt).0[3] = USER_CODE;
    (*gdt).0[4] = USER_DATA;
    (*gdt).0[5] = descriptor[0];
    (*gdt).0[6] = descriptor[1];

    let gdtr = Gdtr {
        limit: core::mem::size_of::<Gdt>() as u16 - 1,
        base: core::ptr::addr_of!(GDT) as u64,
    };
    core::arch::asm!("lgdt [{}]", in(reg) &gdtr, options(nostack));
    core::arch::asm!(
        "mov eax, 0x28",
        "ltr ax",
        out("rax") _,
        options(nostack)
    );
}

#[cfg(target_os = "none")]
fn tss_descriptor(base: u64, limit: u64) -> [u64; 2] {
    let low = (limit & 0xFFFF)
        | ((base & 0x00FF_FFFF) << 16)
        | (0x89u64 << 40)
        | (((base >> 24) & 0xFF) << 56);
    [low, base >> 32]
}

#[cfg(target_os = "none")]
#[no_mangle]
pub extern "C" fn syscall_handler(
    number: u64,
    _argument1: u64,
    _argument2: u64,
    _argument3: u64,
) -> u64 {
    match number {
        0 => crate::desktop::poll(),
        1 => {
            crate::desktop::draw_app();
            0
        }
        _ => u64::MAX,
    }
}
