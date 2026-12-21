#[inline(always)]
fn syscall(number: u64, argument: u64) -> u64 {
    let result: u64;
    unsafe {
        core::arch::asm!(
            "int 0x80",
            inlateout("rax") number => result,
            in("rdi") argument,
            in("rsi") 0u64,
            in("rdx") 0u64,
        );
    }
    result
}

#[no_mangle]
#[link_section = ".user.text"]
pub extern "C" fn user_main() -> ! {
    syscall(1, 0);
    loop {
        if syscall(0, 0) != 0 {
            syscall(63, 0);
        }
    }
}
