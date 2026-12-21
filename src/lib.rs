#![cfg_attr(not(test), no_std)]

pub mod cursor;
pub mod desktop;
pub mod font;
pub mod framebuffer;
pub mod fs;
#[cfg(target_os = "none")]
mod interrupts;
#[cfg(target_os = "none")]
pub(crate) mod io;
pub mod keyboard;
pub mod memory;
pub mod modes;
pub mod mouse;
pub mod multiboot;
pub mod serial;
pub mod terminal;
#[cfg(target_os = "none")]
pub mod user;

#[cfg(target_os = "none")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    serial::write_str("\r\nMistralOS: kernel panic\r\n");
    loop {
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

#[cfg(target_os = "none")]
#[no_mangle]
pub extern "C" fn kernel_main(multiboot_info: u32) -> ! {
    serial::init();
    interrupts::init();
    modes::init();
    memory::init();
    keyboard::init();
    mouse::init();
    let information = multiboot::from_raw(multiboot_info);
    framebuffer::init(information.framebuffer);
    let mut terminal = terminal::Terminal::new();
    terminal.init(information.memory_total);
    cursor::hide();
    desktop::init();
    cursor::show();
    modes::enter();
    terminal.init(information.memory_total);
    desktop::draw_taskbar();

    loop {
        if let Some(key) = keyboard::poll() {
            terminal.handle_key(key);
        }
        if let Some(event) = mouse::poll() {
            cursor::move_by(event.dx, event.dy);
        }
        core::hint::spin_loop();
    }
}
