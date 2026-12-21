use crate::{cursor, framebuffer, keyboard, mouse};

const BACKGROUND: u32 = 0x001B_2A41;
const BAR: u32 = 0x0010_2030;
const TASKBAR: u32 = 0x002A_2A2A;
const WINDOW: u32 = 0x001B_1B1B;
const TITLE: u32 = 0x0035_5C7D;
const BORDER: u32 = 0x00A0_A0A0;
const WHITE: u32 = 0x00FF_FFFF;
const CYAN: u32 = 0x0055_FFFF;
const GREEN: u32 = 0x0055_FF55;

pub fn init() {
    let (width, height) = framebuffer::pixel_dimensions();
    framebuffer::fill_rect(0, 0, width, height, BACKGROUND);
    framebuffer::fill_rect(0, 0, width, 24, BAR);
    text(8, 4, "MistralOS Bureau", CYAN, BAR);
    text(16, 48, "Applications", WHITE, BACKGROUND);
    text(16, 64, "Fichiers", WHITE, BACKGROUND);
    draw_taskbar();
}

pub fn draw_taskbar() {
    let (width, height) = framebuffer::pixel_dimensions();
    let y = height.saturating_sub(32);
    framebuffer::fill_rect(0, y, width, 32, TASKBAR);
    text(8, y + 8, "Terminal", WHITE, TASKBAR);
    text(104, y + 8, "Fichiers", WHITE, TASKBAR);
    text(208, y + 8, "User App", CYAN, TASKBAR);
    text(width.saturating_sub(88), y + 8, "Bureau", GREEN, TASKBAR);
}

pub fn draw_app() {
    window(128, 64, 640, 320, "Application utilisateur - CPL3");
    text(152, 112, "Mode utilisateur actif", GREEN, WINDOW);
    text(
        152,
        136,
        "L'application passe par les syscalls.",
        WHITE,
        WINDOW,
    );
    text(
        152,
        160,
        "Echap ou Terminal: retour au noyau.",
        WHITE,
        WINDOW,
    );
    text(
        152,
        184,
        "Framebuffer reserve au compositeur.",
        CYAN,
        WINDOW,
    );
}

pub fn draw_files() {
    window(128, 64, 640, 320, "Explorateur");
    text(152, 112, "hello.txt", WHITE, WINDOW);
    text(152, 136, "readme.txt", WHITE, WINDOW);
    text(152, 160, "docs/motd.txt", WHITE, WINDOW);
    text(152, 184, "Systeme de fichiers RAM", CYAN, WINDOW);
}

pub fn poll() -> u64 {
    if let Some(key) = keyboard::poll() {
        if key == keyboard::Key::Escape {
            return 1;
        }
    }
    if let Some(event) = mouse::poll() {
        cursor::move_by(event.dx, event.dy);
        if event.left {
            let (x, y) = cursor::position();
            let (_, height) = framebuffer::pixel_dimensions();
            if y >= height as i32 - 32 {
                if x < 96 {
                    return 1;
                }
                if x < 192 {
                    draw_files();
                } else {
                    draw_app();
                }
            }
        }
    }
    0
}

fn window(x: usize, y: usize, width: usize, height: usize, title: &str) {
    framebuffer::fill_rect(x, y, width, height, BORDER);
    framebuffer::fill_rect(
        x + 1,
        y + 1,
        width.saturating_sub(2),
        height.saturating_sub(2),
        WINDOW,
    );
    framebuffer::fill_rect(x + 1, y + 1, width.saturating_sub(2), 24, TITLE);
    text(x + 8, y + 7, title, WHITE, TITLE);
}

fn text(x: usize, y: usize, value: &str, foreground: u32, background: u32) {
    for (index, character) in value.chars().enumerate() {
        framebuffer::draw_char(x + index * 8, y, character, foreground, background);
    }
}
