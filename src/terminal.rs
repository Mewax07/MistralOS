use crate::{cursor, framebuffer, fs, keyboard, memory, serial};

const INPUT_CAPACITY: usize = 256;
const BLACK: u32 = 0x0000_0000;

#[derive(Clone, Copy)]
pub enum Color {
    White,
    Gray,
    Red,
    Green,
    Blue,
    Yellow,
    Cyan,
    Magenta,
}

impl Color {
    pub fn rgb(self) -> u32 {
        match self {
            Self::White => 0x00FF_FFFF,
            Self::Gray => 0x00A0_A0A0,
            Self::Red => 0x00FF_5555,
            Self::Green => 0x0055_FF55,
            Self::Blue => 0x5555_FFFF,
            Self::Yellow => 0x00FF_FF55,
            Self::Cyan => 0x0055_FFFF,
            Self::Magenta => 0x00FF_55FF,
        }
    }

    pub fn parse(value: &[u8]) -> Option<Self> {
        match value {
            b"white" => Some(Self::White),
            b"gray" | b"grey" => Some(Self::Gray),
            b"red" => Some(Self::Red),
            b"green" => Some(Self::Green),
            b"blue" => Some(Self::Blue),
            b"yellow" => Some(Self::Yellow),
            b"cyan" => Some(Self::Cyan),
            b"magenta" => Some(Self::Magenta),
            _ => None,
        }
    }
}

pub struct Terminal {
    input: [u8; INPUT_CAPACITY],
    input_len: usize,
    row: usize,
    column: usize,
    color: Color,
    files: fs::FileSystem,
    memory_total: u64,
    suppress_prompt: bool,
}

impl Terminal {
    pub const fn new() -> Self {
        Self {
            input: [0; INPUT_CAPACITY],
            input_len: 0,
            row: 0,
            column: 0,
            color: Color::White,
            files: fs::FileSystem::new(),
            memory_total: 0,
            suppress_prompt: false,
        }
    }

    pub fn init(&mut self, memory_total: u64) {
        self.memory_total = memory_total;
        self.color = Color::White;
        self.suppress_prompt = false;
        let _ = self.files.write("hello.txt", b"Bonjour depuis MistralOS!");
        let _ = self
            .files
            .write("readme.txt", b"Tapez help pour voir les commandes.");
        let _ = self
            .files
            .write("docs/motd.txt", b"MistralOS - Rust sans crates externes");
        framebuffer::clear(BLACK);
        cursor::init();
        self.row = 0;
        self.column = 0;
        self.write_str("\nMistralOS 0.1\n");
        self.write_str("Noyau Rust x86_64 - terminal interactif\n");
        self.write_str("Tapez help pour commencer.\n");
        self.prompt();
    }

    pub fn handle_key(&mut self, key: keyboard::Key) {
        match key {
            keyboard::Key::Char(byte) => {
                if self.input_len < INPUT_CAPACITY {
                    self.input[self.input_len] = byte;
                    self.input_len += 1;
                    serial::write_byte(byte);
                    cursor::hide();
                    self.put_char(byte);
                    cursor::show();
                }
            }
            keyboard::Key::Enter => {
                self.write_str("\n");
                let length = self.input_len;
                let mut command = [0u8; INPUT_CAPACITY];
                command[..length].copy_from_slice(&self.input[..length]);
                self.input_len = 0;
                self.execute(&command[..length]);
                if self.suppress_prompt {
                    self.suppress_prompt = false;
                } else {
                    self.prompt();
                }
            }
            keyboard::Key::Backspace => self.backspace(),
            keyboard::Key::Tab => self.write_str("    "),
            keyboard::Key::Escape => {
                self.input_len = 0;
                self.write_str("^C\n");
                self.prompt();
            }
            _ => {}
        }
    }

    fn execute(&mut self, command: &[u8]) {
        let (name, argument) = split_command(command);
        match name {
            b"" => {}
            b"help" => self.write_str(
                "Commandes:\n  help              afficher cette aide\n  ls                lister les fichiers\n  cat <fichier>     afficher un fichier\n  write <fichier> <texte>  créer ou modifier un fichier\n  rm <fichier>      supprimer un fichier\n  echo <texte>      afficher du texte\n  color <couleur>   red, green, blue, yellow, cyan, magenta, white, gray\n  clear             effacer l'écran\n  mem               afficher la mémoire\n  about             informations sur le système\n  desktop           lancer l'application utilisateur CPL3\n  reboot            redémarrer la machine\n",
            ),
            b"ls" => {
                for index in 0..self.files.len() {
                    let mut name = [0u8; fs::MAX_NAME];
                    let mut length = 0;
                    if let Some(entry_name) = self.files.name_at(index) {
                        length = entry_name.len();
                        name[..length].copy_from_slice(entry_name.as_bytes());
                    }
                    self.write_str(text(&name[..length]));
                    self.write_str("\n");
                }
            }
            b"cat" => {
                if argument.is_empty() {
                    self.write_str("usage: cat <fichier>\n");
                    return;
                }
                if let Some(contents) = self.files.read(text(argument)) {
                    let mut copy = [0u8; fs::MAX_FILE_SIZE];
                    let length = contents.len();
                    copy[..length].copy_from_slice(contents);
                    self.write_str(text(&copy[..length]));
                    self.write_str("\n");
                } else {
                    self.write_str("fichier introuvable\n");
                }
            }
            b"write" => {
                let (path, contents) = split_command(argument);
                if path.is_empty() || contents.is_empty() {
                    self.write_str("usage: write <fichier> <texte>\n");
                    return;
                }
                match self.files.write(text(path), contents) {
                    Ok(()) => self.write_str("fichier enregistré\n"),
                    Err(message) => self.write_str(message),
                }
            }
            b"rm" => {
                if self.files.remove(text(argument)) {
                    self.write_str("fichier supprimé\n");
                } else {
                    self.write_str("fichier introuvable\n");
                }
            }
            b"echo" => {
                self.write_str(text(argument));
                self.write_str("\n");
            }
            b"color" => {
                if let Some(color) = Color::parse(argument) {
                    self.color = color;
                    self.write_str("couleur modifiée\n");
                } else {
                    self.write_str("couleurs: red green blue yellow cyan magenta white gray\n");
                }
            }
            b"clear" => self.clear(),
            b"mem" => {
                let (capacity, used, free) = memory::stats();
                self.write_str("mémoire: total=");
                self.write_number(capacity as u64);
                self.write_str(", utilisé=");
                self.write_number(used as u64);
                self.write_str(", libre=");
                self.write_number(free as u64);
                self.write_str(", RAM=");
                self.write_number(self.memory_total);
                self.write_str(" o\n");
            }
            b"about" => self.write_str("MistralOS: noyau x86_64 no_std, Multiboot2, PS/2 et framebuffer.\n"),
            b"desktop" => {
                cursor::hide();
                crate::desktop::init();
                cursor::show();
                crate::modes::enter();
                self.init(self.memory_total);
                crate::desktop::draw_taskbar();
                self.suppress_prompt = true;
            }
            b"reboot" => keyboard::reboot(),
            _ => self.write_str("commande inconnue; tapez help\n"),
        }
    }

    fn prompt(&mut self) {
        let previous = self.color;
        self.color = Color::Cyan;
        self.write_str("mistral> ");
        self.color = previous;
    }

    fn clear(&mut self) {
        cursor::hide();
        framebuffer::clear(BLACK);
        self.row = 0;
        self.column = 0;
        serial::write_str("\x1b[2J\x1b[H");
        cursor::show();
    }

    fn write_str(&mut self, value: &str) {
        cursor::hide();
        serial::write_str(value);
        for byte in value.bytes() {
            match byte {
                b'\n' => self.new_line(),
                b'\r' => self.column = 0,
                b'\t' => {
                    for _ in 0..4 {
                        self.put_char(b' ');
                    }
                }
                0x20..=0x7E => self.put_char(byte),
                _ => {}
            }
        }
        cursor::show();
    }

    fn put_char(&mut self, byte: u8) {
        let (columns, rows) = framebuffer::text_dimensions();
        if self.column >= columns {
            self.column = 0;
            self.new_line();
        }
        if self.row >= rows {
            framebuffer::clear(BLACK);
            self.row = 0;
            self.column = 0;
        }
        framebuffer::draw_char(
            self.column * 8,
            self.row * 8,
            byte as char,
            self.color.rgb(),
            BLACK,
        );
        self.column += 1;
    }

    fn new_line(&mut self) {
        self.column = 0;
        self.row += 1;
        let (_, rows) = framebuffer::text_dimensions();
        if self.row >= rows {
            framebuffer::clear(BLACK);
            self.row = 0;
        }
    }

    fn backspace(&mut self) {
        if self.input_len == 0 {
            return;
        }
        self.input_len -= 1;
        if self.column > 0 {
            self.column -= 1;
        } else if self.row > 0 {
            self.row -= 1;
            let (columns, _) = framebuffer::text_dimensions();
            self.column = columns - 1;
        }
        serial::write_str("\x08 \x08");
        cursor::hide();
        framebuffer::draw_char(self.column * 8, self.row * 8, ' ', self.color.rgb(), BLACK);
        cursor::show();
    }

    fn write_number(&mut self, value: u64) {
        let mut buffer = [0u8; 32];
        let mut length = 0;
        let mut remaining = value;
        if remaining == 0 {
            self.write_str("0");
            return;
        }
        while remaining != 0 {
            buffer[length] = b'0' + (remaining % 10) as u8;
            length += 1;
            remaining /= 10;
        }
        while length > 0 {
            length -= 1;
            serial::write_byte(buffer[length]);
            self.put_char(buffer[length]);
        }
    }
}

impl Default for Terminal {
    fn default() -> Self {
        Self::new()
    }
}

fn split_command(command: &[u8]) -> (&[u8], &[u8]) {
    let start = command
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .unwrap_or(command.len());
    let command = &command[start..];
    let split = command
        .iter()
        .position(|byte| byte.is_ascii_whitespace())
        .unwrap_or(command.len());
    let name = &command[..split];
    let argument_start = command[split..]
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .map(|offset| split + offset)
        .unwrap_or(command.len());
    let argument = &command[argument_start..];
    let argument_end = argument
        .iter()
        .rposition(|byte| !byte.is_ascii_whitespace())
        .map(|index| index + 1)
        .unwrap_or(0);
    (name, &argument[..argument_end])
}

fn text(bytes: &[u8]) -> &str {
    core::str::from_utf8(bytes).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::split_command;

    #[test]
    fn splits_commands_and_arguments() {
        assert_eq!(
            split_command(b"  cat   hello.txt "),
            (&b"cat"[..], &b"hello.txt"[..])
        );
        assert_eq!(
            split_command(b"write a.txt hello world"),
            (&b"write"[..], &b"a.txt hello world"[..])
        );
        assert_eq!(split_command(b""), (&b""[..], &b""[..]));
    }
}
