pub const MAX_FILES: usize = 16;
pub const MAX_NAME: usize = 32;
pub const MAX_FILE_SIZE: usize = 512;

#[derive(Clone, Copy)]
pub struct FileEntry {
    used: bool,
    name_len: usize,
    name: [u8; MAX_NAME],
    len: usize,
    data: [u8; MAX_FILE_SIZE],
}

impl FileEntry {
    const fn empty() -> Self {
        Self {
            used: false,
            name_len: 0,
            name: [0; MAX_NAME],
            len: 0,
            data: [0; MAX_FILE_SIZE],
        }
    }

    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("")
    }

    pub fn contents(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

pub struct FileSystem {
    entries: [FileEntry; MAX_FILES],
}

impl FileSystem {
    pub const fn new() -> Self {
        Self {
            entries: [FileEntry::empty(); MAX_FILES],
        }
    }

    pub fn write(&mut self, name: &str, contents: &[u8]) -> Result<(), &'static str> {
        if name.is_empty() || name.len() >= MAX_NAME {
            return Err("nom de fichier invalide");
        }
        if contents.len() > MAX_FILE_SIZE {
            return Err("fichier trop grand");
        }
        if !name
            .bytes()
            .all(|byte| byte.is_ascii_graphic() || byte == b'/' || byte == b'.')
        {
            return Err("nom de fichier invalide");
        }

        let existing = self
            .entries
            .iter_mut()
            .find(|entry| entry.used && entry.name() == name);
        let entry = match existing {
            Some(entry) => entry,
            None => {
                let empty = self.entries.iter_mut().find(|entry| !entry.used);
                match empty {
                    Some(entry) => entry,
                    None => return Err("système de fichiers plein"),
                }
            }
        };

        entry.name[..name.len()].copy_from_slice(name.as_bytes());
        entry.name_len = name.len();
        entry.data[..contents.len()].copy_from_slice(contents);
        entry.len = contents.len();
        entry.used = true;
        Ok(())
    }

    pub fn read(&self, name: &str) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|entry| entry.used && entry.name() == name)
            .map(|entry| entry.contents())
    }

    pub fn remove(&mut self, name: &str) -> bool {
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| entry.used && entry.name() == name)
        {
            entry.used = false;
            true
        } else {
            false
        }
    }

    pub fn entries(&self) -> impl Iterator<Item = &FileEntry> {
        self.entries.iter().filter(|entry| entry.used)
    }

    pub fn len(&self) -> usize {
        self.entries.iter().filter(|entry| entry.used).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn name_at(&self, index: usize) -> Option<&str> {
        self.entries
            .iter()
            .filter(|entry| entry.used)
            .nth(index)
            .map(|entry| entry.name())
    }
}

impl Default for FileSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_reads_overwrites_and_removes_files() {
        let mut fs = FileSystem::new();
        fs.write("hello.txt", b"bonjour").unwrap();
        assert_eq!(fs.read("hello.txt"), Some(&b"bonjour"[..]));
        fs.write("hello.txt", b"salut").unwrap();
        assert_eq!(fs.read("hello.txt"), Some(&b"salut"[..]));
        assert!(fs.remove("hello.txt"));
        assert_eq!(fs.read("hello.txt"), None);
    }

    #[test]
    fn enforces_capacity_and_name_limits() {
        let mut fs = FileSystem::new();
        assert!(fs.write("", b"x").is_err());
        assert!(fs.write("bad name", b"x").is_err());
        assert!(fs.write("large", &[0; MAX_FILE_SIZE + 1]).is_err());
        for index in 0..MAX_FILES {
            let name = [b'a' + index as u8, 0];
            let name = core::str::from_utf8(&name[..1]).unwrap();
            fs.write(name, b"x").unwrap();
        }
        assert!(fs.write("z", b"x").is_err());
    }
}
