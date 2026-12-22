use crate::framebuffer;

const SIZE: usize = 8;
const SHAPE: [u8; SIZE] = [0x80, 0xC0, 0xE0, 0xF0, 0xF8, 0xFC, 0xF0, 0xC0];

struct Cursor {
    x: i32,
    y: i32,
    saved: [u32; SIZE * SIZE],
    saved_x: i32,
    saved_y: i32,
    visible: bool,
}

impl Cursor {
    const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            saved: [0; SIZE * SIZE],
            saved_x: 0,
            saved_y: 0,
            visible: false,
        }
    }

    fn move_by(&mut self, dx: i16, dy: i16) {
        let (width, height) = framebuffer::pixel_dimensions();
        if !framebuffer::is_active() {
            return;
        }
        let max_x = width as i32 - 1;
        let max_y = height as i32 - 1;
        let new_x = (self.x + dx as i32).clamp(0, max_x);
        let new_y = (self.y + dy as i32).clamp(0, max_y);
        self.hide();
        self.x = new_x;
        self.y = new_y;
        self.show();
    }

    fn hide(&mut self) {
        if !self.visible {
            return;
        }
        for row in 0..SIZE {
            for column in 0..SIZE {
                let x = self.saved_x + column as i32;
                let y = self.saved_y + row as i32;
                if x >= 0 && y >= 0 {
                    framebuffer::write_pixel(
                        x as usize,
                        y as usize,
                        self.saved[row * SIZE + column],
                    );
                }
            }
        }
        self.visible = false;
    }

    fn show(&mut self) {
        if !framebuffer::is_active() {
            return;
        }
        let (width, height) = framebuffer::pixel_dimensions();
        self.saved_x = self.x;
        self.saved_y = self.y;
        for row in 0..SIZE {
            for column in 0..SIZE {
                let x = self.x + column as i32;
                let y = self.y + row as i32;
                if x >= 0 && y >= 0 && x < width as i32 && y < height as i32 {
                    self.saved[row * SIZE + column] =
                        framebuffer::read_pixel(x as usize, y as usize);
                } else {
                    self.saved[row * SIZE + column] = 0;
                }
            }
        }
        for (row, shape) in SHAPE.iter().enumerate() {
            for column in 0..SIZE {
                if shape & (0x80 >> column) != 0 {
                    let x = self.x + column as i32;
                    let y = self.y + row as i32;
                    if x >= 0 && y >= 0 && x < width as i32 && y < height as i32 {
                        framebuffer::write_pixel(x as usize, y as usize, 0x00FF_FFFF);
                    }
                }
            }
        }
        self.visible = true;
    }
}

static mut CURSOR: Cursor = Cursor::new();

pub fn init() {
    unsafe {
        let cursor = &mut *core::ptr::addr_of_mut!(CURSOR);
        let (width, height) = framebuffer::pixel_dimensions();
        cursor.x = (width / 2) as i32;
        cursor.y = (height / 2) as i32;
        cursor.visible = false;
        cursor.show();
    }
}

pub fn move_by(dx: i16, dy: i16) {
    unsafe {
        (*core::ptr::addr_of_mut!(CURSOR)).move_by(dx, dy);
    }
}

pub fn position() -> (i32, i32) {
    unsafe {
        let cursor = &*core::ptr::addr_of!(CURSOR);
        (cursor.x, cursor.y)
    }
}

pub fn hide() {
    unsafe {
        (*core::ptr::addr_of_mut!(CURSOR)).hide();
    }
}

pub fn show() {
    unsafe {
        (*core::ptr::addr_of_mut!(CURSOR)).show();
    }
}
