#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FramebufferInfo {
    pub address: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    pub kind: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub framebuffer: Option<FramebufferInfo>,
    pub memory_total: u64,
}

pub fn parse(bytes: &[u8]) -> Info {
    let mut info = Info::default();
    if bytes.len() < 8 {
        return info;
    }

    let total = read_u32(bytes, 0) as usize;
    if total < 8 || total > bytes.len() {
        return info;
    }

    let mut offset = 8usize;
    while offset + 8 <= total {
        let kind = read_u32(bytes, offset);
        let size = read_u32(bytes, offset + 4) as usize;
        if size < 8 || offset + size > total {
            break;
        }

        match kind {
            6 => parse_memory_map(bytes, offset, size, &mut info),
            8 if size >= 30 && bytes[offset + 29] == 1 => {
                info.framebuffer = Some(FramebufferInfo {
                    address: read_u64(bytes, offset + 8),
                    pitch: read_u32(bytes, offset + 16),
                    width: read_u32(bytes, offset + 20),
                    height: read_u32(bytes, offset + 24),
                    bpp: bytes[offset + 28],
                    kind: bytes[offset + 29],
                });
            }
            _ => {}
        }

        if kind == 0 {
            break;
        }
        offset += (size + 7) & !7;
    }

    info
}

fn parse_memory_map(bytes: &[u8], offset: usize, size: usize, info: &mut Info) {
    if size < 16 {
        return;
    }
    let entry_size = read_u32(bytes, offset + 8) as usize;
    if entry_size < 24 {
        return;
    }
    let start = offset + 16;
    let end = offset + size;
    let mut entry = start;
    while entry + entry_size <= end {
        let length = read_u64(bytes, entry + 8);
        let kind = read_u32(bytes, entry + 16);
        if kind == 1 {
            info.memory_total = info.memory_total.saturating_add(length);
        }
        entry += entry_size;
    }
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    let mut value = 0u32;
    for index in 0..4 {
        value |= (bytes[offset + index] as u32) << (index * 8);
    }
    value
}

fn read_u64(bytes: &[u8], offset: usize) -> u64 {
    let mut value = 0u64;
    for index in 0..8 {
        value |= (bytes[offset + index] as u64) << (index * 8);
    }
    value
}

#[cfg(target_os = "none")]
pub fn from_raw(address: u32) -> Info {
    if address == 0 {
        return Info::default();
    }
    let total = unsafe { core::ptr::read_volatile(address as *const u32) } as usize;
    if total < 8 || total > 1024 * 1024 {
        return Info::default();
    }
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, total) };
    parse(bytes)
}

#[cfg(not(target_os = "none"))]
pub fn from_raw(_address: u32) -> Info {
    Info::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    fn push_u32(bytes: &mut Vec<u8>, value: u32) {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn push_u64(bytes: &mut Vec<u8>, value: u64) {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn parses_framebuffer_and_available_memory() {
        let mut bytes = Vec::new();
        push_u32(&mut bytes, 0);
        push_u32(&mut bytes, 0);

        push_u32(&mut bytes, 6);
        push_u32(&mut bytes, 40);
        push_u32(&mut bytes, 24);
        push_u32(&mut bytes, 0);
        push_u64(&mut bytes, 0);
        push_u64(&mut bytes, 4096);
        push_u32(&mut bytes, 1);
        push_u32(&mut bytes, 0);

        push_u32(&mut bytes, 8);
        push_u32(&mut bytes, 32);
        push_u64(&mut bytes, 0xFD000000);
        push_u32(&mut bytes, 4096);
        push_u32(&mut bytes, 1024);
        push_u32(&mut bytes, 768);
        bytes.push(32);
        bytes.push(1);
        bytes.extend_from_slice(&[0; 2]);

        push_u32(&mut bytes, 0);
        push_u32(&mut bytes, 8);
        let total = bytes.len() as u32;
        bytes[0..4].copy_from_slice(&total.to_le_bytes());

        let info = parse(&bytes);
        assert_eq!(info.memory_total, 4096);
        let framebuffer = info.framebuffer.unwrap();
        assert_eq!(framebuffer.address, 0xFD000000);
        assert_eq!(framebuffer.width, 1024);
        assert_eq!(framebuffer.height, 768);
        assert_eq!(framebuffer.bpp, 32);
    }

    #[test]
    fn rejects_truncated_information() {
        assert_eq!(parse(&[1, 2, 3]), Info::default());
        let mut bytes = vec![0; 8];
        bytes[0..4].copy_from_slice(&100u32.to_le_bytes());
        assert_eq!(parse(&bytes), Info::default());
    }
}
