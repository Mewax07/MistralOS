#[cfg(target_os = "none")]
use crate::io;

pub fn init() {
    #[cfg(target_os = "none")]
    unsafe {
        io::outb(0x3F9, 0x00);
        io::outb(0x3FB, 0x80);
        io::outb(0x3F8, 0x03);
        io::outb(0x3F9, 0x00);
        io::outb(0x3FB, 0x03);
        io::outb(0x3FA, 0xC7);
        io::outb(0x3FC, 0x0B);
    }
}

pub fn write_str(value: &str) {
    for byte in value.bytes() {
        write_byte(byte);
    }
}

pub fn write_byte(byte: u8) {
    #[cfg(target_os = "none")]
    unsafe {
        while io::inb(0x3FD) & 0x20 == 0 {}
        io::outb(0x3F8, byte);
    }
    #[cfg(not(target_os = "none"))]
    let _ = byte;
}

pub fn write_u64(mut value: u64) {
    if value == 0 {
        write_byte(b'0');
        return;
    }
    let mut digits = [0u8; 20];
    let mut length = 0;
    while value != 0 {
        digits[length] = b'0' + (value % 10) as u8;
        length += 1;
        value /= 10;
    }
    while length > 0 {
        length -= 1;
        write_byte(digits[length]);
    }
}
