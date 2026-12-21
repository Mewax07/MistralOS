#[cfg(target_os = "none")]
use crate::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(u8),
    Enter,
    Backspace,
    Tab,
    Escape,
    Up,
    Down,
    Left,
    Right,
}

pub struct KeyDecoder {
    shift: bool,
    caps: bool,
    extended: bool,
}

impl KeyDecoder {
    pub const fn new() -> Self {
        Self {
            shift: false,
            caps: false,
            extended: false,
        }
    }

    pub fn push(&mut self, scancode: u8) -> Option<Key> {
        if scancode == 0xE0 {
            self.extended = true;
            return None;
        }
        if self.extended {
            self.extended = false;
            return match scancode {
                0x48 => Some(Key::Up),
                0x50 => Some(Key::Down),
                0x4B => Some(Key::Left),
                0x4D => Some(Key::Right),
                _ => None,
            };
        }

        match scancode {
            0x2A | 0x36 => {
                self.shift = true;
                return None;
            }
            0xAA | 0xB6 => {
                self.shift = false;
                return None;
            }
            0x3A => {
                self.caps = !self.caps;
                return None;
            }
            0x0E => return Some(Key::Backspace),
            0x1C => return Some(Key::Enter),
            0x0F => return Some(Key::Tab),
            0x01 => return Some(Key::Escape),
            _ => {}
        }
        if scancode & 0x80 != 0 {
            return None;
        }

        let plain = match scancode {
            0x02 => b'1',
            0x03 => b'2',
            0x04 => b'3',
            0x05 => b'4',
            0x06 => b'5',
            0x07 => b'6',
            0x08 => b'7',
            0x09 => b'8',
            0x0A => b'9',
            0x0B => b'0',
            0x0C => b'-',
            0x0D => b'=',
            0x10 => b'q',
            0x11 => b'w',
            0x12 => b'e',
            0x13 => b'r',
            0x14 => b't',
            0x15 => b'y',
            0x16 => b'u',
            0x17 => b'i',
            0x18 => b'o',
            0x19 => b'p',
            0x1E => b'a',
            0x1F => b's',
            0x20 => b'd',
            0x21 => b'f',
            0x22 => b'g',
            0x23 => b'h',
            0x24 => b'j',
            0x25 => b'k',
            0x26 => b'l',
            0x2C => b'z',
            0x2D => b'x',
            0x2E => b'c',
            0x2F => b'v',
            0x30 => b'b',
            0x31 => b'n',
            0x32 => b'm',
            0x39 => b' ',
            0x27 => b';',
            0x33 => b',',
            0x34 => b'.',
            0x35 => b'/',
            0x28 => b'\'',
            0x2B => b'\\',
            0x1A => b'[',
            0x1B => b']',
            0x29 => b'`',
            _ => return None,
        };
        let shifted = match plain {
            b'1' => b'!',
            b'2' => b'@',
            b'3' => b'#',
            b'4' => b'$',
            b'5' => b'%',
            b'6' => b'^',
            b'7' => b'&',
            b'8' => b'*',
            b'9' => b'(',
            b'0' => b')',
            b';' => b':',
            b',' => b'<',
            b'.' => b'>',
            b'/' => b'?',
            b'\'' => b'"',
            b'\\' => b'|',
            b'[' => b'{',
            b']' => b'}',
            b'`' => b'~',
            b'-' => b'_',
            b'=' => b'+',
            letter => letter,
        };
        let letter = plain.is_ascii_alphabetic();
        let uppercase = self.shift ^ self.caps;
        let value = if letter && uppercase {
            shifted.to_ascii_uppercase()
        } else if self.shift {
            shifted
        } else {
            plain
        };
        Some(Key::Char(value))
    }
}

impl Default for KeyDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "none")]
static mut DECODER: KeyDecoder = KeyDecoder::new();

pub fn init() {
    #[cfg(target_os = "none")]
    unsafe {
        for _ in 0..32 {
            if io::inb(0x64) & 1 == 0 {
                break;
            }
            io::inb(0x60);
        }
    }
}

pub fn poll() -> Option<Key> {
    #[cfg(target_os = "none")]
    unsafe {
        let status = io::inb(0x64);
        if status & 0x01 == 0 || status & 0x20 != 0 {
            return None;
        }
        let scancode = io::inb(0x60);
        return (&mut *core::ptr::addr_of_mut!(DECODER)).push(scancode);
    }
    #[cfg(not(target_os = "none"))]
    None
}

pub fn reboot() -> ! {
    #[cfg(target_os = "none")]
    unsafe {
        io::outb(0x64, 0xFE);
    }
    loop {
        #[cfg(target_os = "none")]
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
        core::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_shift_caps_and_special_keys() {
        let mut decoder = KeyDecoder::new();
        assert_eq!(decoder.push(0x1E), Some(Key::Char(b'a')));
        assert_eq!(decoder.push(0x2A), None);
        assert_eq!(decoder.push(0x1E), Some(Key::Char(b'A')));
        assert_eq!(decoder.push(0xAA), None);
        assert_eq!(decoder.push(0x3A), None);
        assert_eq!(decoder.push(0x1E), Some(Key::Char(b'A')));
        assert_eq!(decoder.push(0x1C), Some(Key::Enter));
        assert_eq!(decoder.push(0x0E), Some(Key::Backspace));
    }

    #[test]
    fn decodes_extended_arrows() {
        let mut decoder = KeyDecoder::new();
        assert_eq!(decoder.push(0xE0), None);
        assert_eq!(decoder.push(0x48), Some(Key::Up));
    }
}
