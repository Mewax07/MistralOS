use crate::{font, multiboot};

pub struct Framebuffer {
    address: usize,
    pitch: usize,
    width: usize,
    height: usize,
    bpp: u8,
    active: bool,
}

impl Framebuffer {
    const fn empty() -> Self {
        Self {
            address: 0,
            pitch: 0,
            width: 0,
            height: 0,
            bpp: 0,
            active: false,
        }
    }

    fn set(&mut self, info: Option<multiboot::FramebufferInfo>) {
        self.active = false;
        let Some(info) = info else { return };
        if info.kind != 1 || info.address == 0 || info.width == 0 || info.height == 0 {
            return;
        }
        if info.bpp != 24 && info.bpp != 32 {
            return;
        }
        let bytes_per_pixel = (info.bpp / 8) as usize;
        let minimum_pitch = info.width as usize * bytes_per_pixel;
        if (info.pitch as usize) < minimum_pitch {
            return;
        }
        let end = info
            .address
            .saturating_add((info.pitch as u64).saturating_mul(info.height as u64));
        if end > 0x1_0000_0000 {
            return;
        }
        self.address = info.address as usize;
        self.pitch = info.pitch as usize;
        self.width = info.width as usize;
        self.height = info.height as usize;
        self.bpp = info.bpp;
        self.active = true;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn pixel_dimensions(&self) -> (usize, usize) {
        if self.active {
            (self.width, self.height)
        } else {
            (640, 480)
        }
    }

    pub fn text_dimensions(&self) -> (usize, usize) {
        if self.active {
            (
                (self.width / font::WIDTH).max(1),
                (self.height / font::HEIGHT).max(1),
            )
        } else {
            (80, 25)
        }
    }

    pub fn clear(&self, color: u32) {
        if self.active {
            self.fill_rect(0, 0, self.width, self.height, color);
        }
    }

    pub fn fill_rect(&self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        if !self.active || x >= self.width || y >= self.height {
            return;
        }
        let end_x = x.saturating_add(width).min(self.width);
        let end_y = y.saturating_add(height).min(self.height);
        for row in y..end_y {
            for column in x..end_x {
                self.write_pixel(column, row, color);
            }
        }
    }

    pub fn draw_char(&self, x: usize, y: usize, character: char, foreground: u32, background: u32) {
        if !self.active {
            return;
        }
        self.fill_rect(x, y, font::WIDTH, font::HEIGHT, background);
        let glyph = font::glyph(character);
        for (row, bits) in glyph.iter().enumerate() {
            for column in 0..font::WIDTH {
                if bits & (1 << column) != 0 {
                    self.write_pixel(x + column, y + row, foreground);
                }
            }
        }
    }

    pub fn read_pixel(&self, x: usize, y: usize) -> u32 {
        if !self.active || x >= self.width || y >= self.height {
            return 0;
        }
        let bytes_per_pixel = (self.bpp / 8) as usize;
        let pointer = (self.address + y * self.pitch + x * bytes_per_pixel) as *const u8;
        unsafe {
            match self.bpp {
                32 => core::ptr::read_volatile(pointer as *const u32),
                24 => {
                    let blue = core::ptr::read_volatile(pointer);
                    let green = core::ptr::read_volatile(pointer.add(1));
                    let red = core::ptr::read_volatile(pointer.add(2));
                    (red as u32) << 16 | (green as u32) << 8 | blue as u32
                }
                _ => 0,
            }
        }
    }

    pub fn write_pixel(&self, x: usize, y: usize, color: u32) {
        if !self.active || x >= self.width || y >= self.height {
            return;
        }
        let bytes_per_pixel = (self.bpp / 8) as usize;
        let pointer = (self.address + y * self.pitch + x * bytes_per_pixel) as *mut u8;
        unsafe {
            match self.bpp {
                32 => core::ptr::write_volatile(pointer as *mut u32, color),
                24 => {
                    core::ptr::write_volatile(pointer, color as u8);
                    core::ptr::write_volatile(pointer.add(1), (color >> 8) as u8);
                    core::ptr::write_volatile(pointer.add(2), (color >> 16) as u8);
                }
                _ => {}
            }
        }
    }
}

static mut FRAMEBUFFER: Framebuffer = Framebuffer::empty();

pub fn init(info: Option<multiboot::FramebufferInfo>) {
    unsafe {
        (*core::ptr::addr_of_mut!(FRAMEBUFFER)).set(info);
    }
}

pub fn is_active() -> bool {
    unsafe { (*core::ptr::addr_of!(FRAMEBUFFER)).is_active() }
}

pub fn pixel_dimensions() -> (usize, usize) {
    unsafe { (*core::ptr::addr_of!(FRAMEBUFFER)).pixel_dimensions() }
}

pub fn text_dimensions() -> (usize, usize) {
    unsafe { (*core::ptr::addr_of!(FRAMEBUFFER)).text_dimensions() }
}

pub fn clear(color: u32) {
    unsafe { (*core::ptr::addr_of!(FRAMEBUFFER)).clear(color) }
}

pub fn fill_rect(x: usize, y: usize, width: usize, height: usize, color: u32) {
    unsafe { (*core::ptr::addr_of!(FRAMEBUFFER)).fill_rect(x, y, width, height, color) }
}

pub fn draw_char(x: usize, y: usize, character: char, foreground: u32, background: u32) {
    unsafe {
        (*core::ptr::addr_of!(FRAMEBUFFER)).draw_char(x, y, character, foreground, background)
    }
}

pub fn read_pixel(x: usize, y: usize) -> u32 {
    unsafe { (*core::ptr::addr_of!(FRAMEBUFFER)).read_pixel(x, y) }
}

pub fn write_pixel(x: usize, y: usize, color: u32) {
    unsafe { (*core::ptr::addr_of!(FRAMEBUFFER)).write_pixel(x, y, color) }
}
