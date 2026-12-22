use mistralos::{font, fs::FileSystem, terminal::Color};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

const WIDTH: usize = 800;
const HEIGHT: usize = 450;
const DESKTOP_BACKGROUND: u32 = 0x001B_2A41;
const DESKTOP_BAR: u32 = 0x0010_2030;
const DESKTOP_TASKBAR: u32 = 0x002A_2A2A;
const DESKTOP_WINDOW: u32 = 0x001B_1B1B;
const DESKTOP_TITLE: u32 = 0x0035_5C7D;
const DESKTOP_BORDER: u32 = 0x00A0_A0A0;
const DESKTOP_GREEN: u32 = 0x0055_FF55;

const PALETTE: [u32; 14] = [
    0x0000_0000,
    0x00FF_FFFF,
    0x0055_FFFF,
    0x00FF_5555,
    0x00A0_A0A0,
    0x0055_FF55,
    0x0055_55FF,
    0x00FF_FF55,
    0x00FF_55FF,
    DESKTOP_BACKGROUND,
    DESKTOP_BAR,
    DESKTOP_TASKBAR,
    DESKTOP_WINDOW,
    DESKTOP_TITLE,
];

struct Raster {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Raster {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
        }
    }

    fn clear(&mut self) {
        self.pixels.fill(0);
    }

    fn set_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x >= self.width || y >= self.height {
            return;
        }
        self.pixels[y * self.width + x] = palette_index(color);
    }

    fn fill_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        for row in y..y.saturating_add(height).min(self.height) {
            for column in x..x.saturating_add(width).min(self.width) {
                self.set_pixel(column, row, color);
            }
        }
    }

    fn draw_char(&mut self, x: usize, y: usize, character: char, color: u32) {
        self.draw_char_background(x, y, character, color, 0);
    }

    fn draw_char_background(
        &mut self,
        x: usize,
        y: usize,
        character: char,
        color: u32,
        background: u32,
    ) {
        self.fill_rect(x, y, font::WIDTH, font::HEIGHT, background);
        let glyph = font::glyph(character);
        for (row, bits) in glyph.iter().enumerate() {
            for column in 0..font::WIDTH {
                if bits & (1 << column) != 0 {
                    self.set_pixel(x + column, y + row, color);
                }
            }
        }
    }

    fn draw_text(&mut self, x: usize, y: usize, value: &str, color: u32, background: u32) {
        for (index, character) in value.chars().enumerate() {
            self.draw_char_background(x + index * font::WIDTH, y, character, color, background);
        }
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, encode_png(self))
    }
}

struct PreviewTerminal {
    raster: Raster,
    row: usize,
    column: usize,
    color: Color,
    files: FileSystem,
}

impl PreviewTerminal {
    fn new() -> Self {
        Self {
            raster: Raster::new(WIDTH, HEIGHT),
            row: 0,
            column: 0,
            color: Color::White,
            files: FileSystem::new(),
        }
    }

    fn init(&mut self) {
        let _ = self.files.write("hello.txt", b"Bonjour depuis MistralOS!");
        let _ = self
            .files
            .write("readme.txt", b"Tapez help pour voir les commandes.");
        let _ = self
            .files
            .write("docs/motd.txt", b"Framebuffer Rust sans QEMU");
        self.clear();
        self.write_str("\nMistralOS 0.1 - apercu framebuffer\n");
        self.write_str("Shell hote - aucune machine virtuelle requise\n");
        self.write_str("Tapez help pour commencer.\n");
        self.prompt();
    }

    fn run(&mut self, command: &str) {
        self.write_str("\n");
        self.execute(command);
        self.prompt();
    }

    fn execute(&mut self, command: &str) {
        let (name, argument) = split_command(command);
        match name {
            "" => {}
            "help" => self.write_str(
                "Commandes:\n  help                 afficher cette aide\n  ls                   lister les fichiers\n  cat <fichier>        afficher un fichier\n  write <fichier> <texte>  creer un fichier\n  rm <fichier>         supprimer un fichier\n  echo <texte>         afficher du texte\n  color <couleur>      red, green, blue, yellow, cyan, magenta, white, gray\n  clear                effacer l'ecran\n  mem                  afficher la memoire\n  about                informations sur le systeme\n",
            ),
            "ls" => {
                for index in 0..self.files.len() {
                    if let Some(name) = self.files.name_at(index) {
                        let name = name.to_string();
                        self.write_str(&name);
                        self.write_str("\n");
                    }
                }
            }
            "cat" => {
                if argument.is_empty() {
                    self.write_str("usage: cat <fichier>\n");
                    return;
                }
                let contents = self.files.read(argument).map(|bytes| bytes.to_vec());
                if let Some(contents) = contents {
                    self.write_str(&String::from_utf8_lossy(&contents));
                    self.write_str("\n");
                } else {
                    self.write_str("fichier introuvable\n");
                }
            }
            "write" => {
                let (path, contents) = split_command(argument);
                if path.is_empty() || contents.is_empty() {
                    self.write_str("usage: write <fichier> <texte>\n");
                    return;
                }
                let result = self.files.write(path, contents.as_bytes());
                match result {
                    Ok(()) => self.write_str("fichier enregistre\n"),
                    Err(message) => self.write_str(message),
                }
            }
            "rm" => {
                if self.files.remove(argument) {
                    self.write_str("fichier supprime\n");
                } else {
                    self.write_str("fichier introuvable\n");
                }
            }
            "echo" => {
                self.write_str(argument);
                self.write_str("\n");
            }
            "color" => {
                if let Some(color) = Color::parse(argument.as_bytes()) {
                    self.color = color;
                    self.write_str("couleur modifiee\n");
                } else {
                    self.write_str("couleurs: red green blue yellow cyan magenta white gray\n");
                }
            }
            "clear" => self.clear(),
            "mem" => self.write_str("memoire: tas=262144 o, RAM=267910144 o\n"),
            "about" => self.write_str("MistralOS: shell hote avec framebuffer logiciel.\n"),
            "reboot" => self.write_str("redemarrage simule\n"),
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
        self.raster.clear();
        self.row = 0;
        self.column = 0;
    }

    fn write_str(&mut self, value: &str) {
        for character in value.chars() {
            match character {
                '\n' => self.new_line(),
                '\r' => self.column = 0,
                '\t' => {
                    for _ in 0..4 {
                        self.put_char(' ');
                    }
                }
                character => self.put_char(character),
            }
        }
    }

    fn put_char(&mut self, character: char) {
        let columns = self.raster.width / font::WIDTH;
        let rows = self.raster.height / font::HEIGHT;
        if self.column >= columns {
            self.column = 0;
            self.new_line();
        }
        if self.row >= rows {
            self.clear();
        }
        self.raster.draw_char(
            self.column * font::WIDTH,
            self.row * font::HEIGHT,
            character,
            self.color.rgb(),
        );
        self.column += 1;
    }

    fn new_line(&mut self) {
        self.column = 0;
        self.row += 1;
        if self.row >= self.raster.height / font::HEIGHT {
            self.clear();
        }
    }

    fn render_desktop(&mut self) {
        self.raster
            .fill_rect(0, 0, WIDTH, HEIGHT, DESKTOP_BACKGROUND);
        self.raster.fill_rect(0, 0, WIDTH, 24, DESKTOP_BAR);
        self.raster
            .draw_text(8, 4, "MistralOS Bureau", 0x0055_FFFF, DESKTOP_BAR);
        self.raster
            .draw_text(16, 48, "Applications", 0x00FF_FFFF, DESKTOP_BACKGROUND);
        self.raster
            .draw_text(16, 64, "Fichiers", 0x00FF_FFFF, DESKTOP_BACKGROUND);

        self.raster.fill_rect(128, 64, 640, 320, DESKTOP_BORDER);
        self.raster.fill_rect(129, 65, 638, 318, DESKTOP_WINDOW);
        self.raster.fill_rect(129, 65, 638, 24, DESKTOP_TITLE);
        self.raster.draw_text(
            136,
            72,
            "Application utilisateur - CPL3",
            0x00FF_FFFF,
            DESKTOP_TITLE,
        );
        self.raster.draw_text(
            152,
            112,
            "Mode utilisateur actif",
            DESKTOP_GREEN,
            DESKTOP_WINDOW,
        );
        self.raster.draw_text(
            152,
            136,
            "L'application passe par les syscalls.",
            0x00FF_FFFF,
            DESKTOP_WINDOW,
        );
        self.raster.draw_text(
            152,
            160,
            "Echap ou Terminal: retour au noyau.",
            0x00FF_FFFF,
            DESKTOP_WINDOW,
        );
        self.raster.draw_text(
            152,
            184,
            "Framebuffer reserve au compositeur.",
            0x0055_FFFF,
            DESKTOP_WINDOW,
        );

        let taskbar_y = HEIGHT - 32;
        self.raster
            .fill_rect(0, taskbar_y, WIDTH, 32, DESKTOP_TASKBAR);
        self.raster
            .draw_text(8, taskbar_y + 8, "Terminal", 0x00FF_FFFF, DESKTOP_TASKBAR);
        self.raster
            .draw_text(104, taskbar_y + 8, "Fichiers", 0x00FF_FFFF, DESKTOP_TASKBAR);
        self.raster
            .draw_text(208, taskbar_y + 8, "User App", 0x0055_FFFF, DESKTOP_TASKBAR);
        self.raster.draw_text(
            WIDTH - 88,
            taskbar_y + 8,
            "Bureau",
            DESKTOP_GREEN,
            DESKTOP_TASKBAR,
        );
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        self.raster.save(path)
    }
}

fn split_command(command: &str) -> (&str, &str) {
    let command = command.trim_start();
    let split = command
        .find(|character: char| character.is_whitespace())
        .unwrap_or(command.len());
    let name = &command[..split];
    let argument = command[split..].trim();
    (name, argument)
}

fn palette_index(color: u32) -> u8 {
    PALETTE
        .iter()
        .position(|candidate| *candidate == color)
        .unwrap_or(1) as u8
}

fn encode_png(raster: &Raster) -> Vec<u8> {
    let mut raw = Vec::with_capacity(raster.height * (raster.width / 2 + 1));
    for y in 0..raster.height {
        raw.push(0);
        for x in (0..raster.width).step_by(2) {
            let left = raster.pixels[y * raster.width + x];
            let right = if x + 1 < raster.width {
                raster.pixels[y * raster.width + x + 1]
            } else {
                0
            };
            raw.push((left << 4) | right);
        }
    }

    let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut header = Vec::new();
    push_u32(&mut header, raster.width as u32);
    push_u32(&mut header, raster.height as u32);
    header.extend_from_slice(&[4, 3, 0, 0, 0]);
    push_chunk(&mut png, b"IHDR", &header);

    let mut palette = Vec::new();
    for color in PALETTE {
        palette.push((color >> 16) as u8);
        palette.push((color >> 8) as u8);
        palette.push(color as u8);
    }
    push_chunk(&mut png, b"PLTE", &palette);
    push_chunk(&mut png, b"IDAT", &zlib_store(&raw));
    push_chunk(&mut png, b"IEND", &[]);
    png
}

fn zlib_store(data: &[u8]) -> Vec<u8> {
    let mut output = vec![0x78, 0x01];
    let mut chunks = data.chunks(65_535).peekable();
    if chunks.peek().is_none() {
        output.extend_from_slice(&[1, 0, 0, 255, 255]);
    } else {
        while let Some(chunk) = chunks.next() {
            let final_block = chunks.peek().is_none();
            output.push(if final_block { 1 } else { 0 });
            let length = chunk.len() as u16;
            output.extend_from_slice(&length.to_le_bytes());
            output.extend_from_slice(&(!length).to_le_bytes());
            output.extend_from_slice(chunk);
        }
    }
    output.extend_from_slice(&adler32(data).to_be_bytes());
    output
}

fn push_chunk(output: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    output.extend_from_slice(&(data.len() as u32).to_be_bytes());
    output.extend_from_slice(kind);
    output.extend_from_slice(data);
    let mut checksum_input = Vec::with_capacity(4 + data.len());
    checksum_input.extend_from_slice(kind);
    checksum_input.extend_from_slice(data);
    output.extend_from_slice(&crc32(&checksum_input).to_be_bytes());
}

fn push_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    let mut first = 1u32;
    let mut second = 0u32;
    for byte in data {
        first = (first + *byte as u32) % 65_521;
        second = (second + first) % 65_521;
    }
    (second << 16) | first
}

fn main() -> io::Result<()> {
    let mut demo = false;
    let mut desktop = false;
    let mut output = PathBuf::from("build/preview.png");
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--demo" => demo = true,
            "--desktop" => desktop = true,
            "--output" => {
                let path = arguments.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "--output attend un chemin")
                })?;
                output = PathBuf::from(path);
            }
            "--help" => {
                println!("Usage: preview [--demo] [--desktop] [--output FICHIER.png]");
                return Ok(());
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("argument inconnu: {argument}"),
                ));
            }
        }
    }

    let mut terminal = PreviewTerminal::new();
    if desktop {
        terminal.render_desktop();
        terminal.save(&output)?;
        println!("Bureau genere: {}", output.display());
        return Ok(());
    }
    terminal.init();
    if demo {
        terminal.run("ls");
        terminal.run("cat hello.txt");
        terminal.run("color red");
        terminal.run("echo Shell framebuffer sans QEMU");
        terminal.run("color cyan");
        terminal.run("mem");
        terminal.save(&output)?;
        println!("Apercu genere: {}", output.display());
        return Ok(());
    }

    terminal.save(&output)?;
    println!("Shell hote: tapez des commandes, quit pour terminer.");
    println!("Apercu PNG: {}", output.display());
    let stdin = io::stdin();
    for line in stdin.lines() {
        let command = line?;
        let command = command.trim();
        if command == "quit" || command == "exit" {
            break;
        }
        terminal.run(command);
        terminal.save(&output)?;
        println!("Apercu mis a jour: {}", output.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_standard_vector() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn png_contains_indexed_header() {
        let raster = Raster::new(2, 2);
        let png = encode_png(&raster);
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 2);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 2);
        assert_eq!(png[24], 4);
        assert_eq!(png[25], 3);
    }
}
