#[cfg(target_os = "none")]
use crate::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseEvent {
    pub dx: i16,
    pub dy: i16,
    pub left: bool,
    pub right: bool,
}

pub struct MouseDecoder {
    packet: [u8; 3],
    length: usize,
}

impl MouseDecoder {
    pub const fn new() -> Self {
        Self {
            packet: [0; 3],
            length: 0,
        }
    }

    pub fn push(&mut self, byte: u8) -> Option<MouseEvent> {
        if self.length == 0 && byte & 0x08 == 0 {
            return None;
        }
        self.packet[self.length] = byte;
        self.length += 1;
        if self.length < 3 {
            return None;
        }
        self.length = 0;
        let first = self.packet[0];
        Some(MouseEvent {
            dx: axis(first & 0x10 != 0, self.packet[1]),
            dy: -axis(first & 0x20 != 0, self.packet[2]),
            left: first & 0x01 != 0,
            right: first & 0x02 != 0,
        })
    }
}

fn axis(negative: bool, value: u8) -> i16 {
    let raw = value as i16 | if negative { 0x100 } else { 0 };
    if negative {
        raw - 0x200
    } else {
        raw
    }
}

impl Default for MouseDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "none")]
static mut DECODER: MouseDecoder = MouseDecoder::new();

pub fn init() {
    #[cfg(target_os = "none")]
    unsafe {
        if !wait_input_clear() {
            return;
        }
        io::outb(0x64, 0xA8);
        if !wait_input_clear() {
            return;
        }
        io::outb(0x64, 0x20);
        if !wait_output_full() {
            return;
        }
        let mut configuration = io::inb(0x60);
        configuration &= !0x10;
        if !wait_input_clear() {
            return;
        }
        io::outb(0x64, 0x60);
        if !wait_input_clear() {
            return;
        }
        io::outb(0x60, configuration);
        mouse_command(0xF6);
        mouse_command(0xF4);
    }
}

pub fn poll() -> Option<MouseEvent> {
    #[cfg(target_os = "none")]
    unsafe {
        if io::inb(0x64) & 0x20 == 0 {
            return None;
        }
        let byte = io::inb(0x60);
        return (&mut *core::ptr::addr_of_mut!(DECODER)).push(byte);
    }
    #[cfg(not(target_os = "none"))]
    None
}

#[cfg(target_os = "none")]
unsafe fn wait_input_clear() -> bool {
    for _ in 0..100_000 {
        if io::inb(0x64) & 0x02 == 0 {
            return true;
        }
    }
    false
}

#[cfg(target_os = "none")]
unsafe fn wait_output_full() -> bool {
    for _ in 0..100_000 {
        if io::inb(0x64) & 0x01 != 0 {
            return true;
        }
    }
    false
}

#[cfg(target_os = "none")]
unsafe fn mouse_command(command: u8) {
    if !wait_input_clear() {
        return;
    }
    io::outb(0x64, 0xD4);
    if !wait_input_clear() {
        return;
    }
    io::outb(0x60, command);
    for _ in 0..100_000 {
        if io::inb(0x64) & 0x01 != 0 {
            let response = io::inb(0x60);
            if response == 0xFA {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_three_byte_packets() {
        let mut decoder = MouseDecoder::new();
        assert_eq!(decoder.push(0x28), None);
        assert_eq!(decoder.push(5), None);
        assert_eq!(
            decoder.push(0xFB),
            Some(MouseEvent {
                dx: 5,
                dy: 5,
                left: false,
                right: false,
            })
        );
    }

    #[test]
    fn resynchronizes_on_header_bit() {
        let mut decoder = MouseDecoder::new();
        assert_eq!(decoder.push(0), None);
        assert_eq!(decoder.push(0x09), None);
        assert_eq!(decoder.push(0xFF), None);
        assert!(decoder.push(0x00).is_some());
    }

    #[test]
    fn decodes_buttons_and_signed_movement() {
        let mut decoder = MouseDecoder::new();
        assert_eq!(decoder.push(0x0B), None);
        assert_eq!(decoder.push(0), None);
        let event = decoder.push(0).unwrap();
        assert!(event.left);
        assert!(event.right);

        let mut decoder = MouseDecoder::new();
        assert_eq!(decoder.push(0x38), None);
        assert_eq!(decoder.push(0), None);
        let event = decoder.push(0).unwrap();
        assert_eq!(event.dx, -256);
        assert_eq!(event.dy, 256);
    }
}
