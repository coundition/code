use ico::IconDir;
use pelite::{FileMap, PeFile};
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

const OURS: &[u8] = include_bytes!("../icons/128x128@2x.png");

pub fn png(folder: &Path, id: &str, program: &Path) -> Vec<u8> {
    [folder.join(format!("goggame-{id}.ico")), program.with_extension("ico")]
        .iter()
        .find_map(|path| largest(File::open(path).ok()?))
        .or_else(|| from_program(program))
        .unwrap_or_else(|| OURS.into())
}

fn from_program(program: &Path) -> Option<Vec<u8>> {
    let map = FileMap::open(program).ok()?;
    let resources = PeFile::from_bytes(&map).ok()?.resources().ok()?;
    let (_, group) = resources.icons().find_map(Result::ok)?;
    let mut icon = Vec::new();
    group.write(&mut icon).ok()?;
    largest(Cursor::new(icon))
}

fn largest(icon: impl Read + Seek) -> Option<Vec<u8>> {
    let icon = IconDir::read(icon).ok()?;
    let entry = icon.entries().iter().max_by_key(|entry| (entry.width(), entry.bits_per_pixel()))?;
    let mut png = Vec::new();
    entry.decode().ok()?.write_png(&mut png).ok()?;
    Some(png)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ico::{IconDirEntry, IconImage, ResourceType};

    #[test]
    fn takes_the_largest_picture_or_ours() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("Game.exe");
        std::fs::write(&program, b"not a program").unwrap();
        assert_eq!(png(folder.path(), "7", &program), OURS);
        let mut icon = IconDir::new(ResourceType::Icon);
        for size in [16, 48, 32] {
            let image = IconImage::from_rgba_data(size, size, vec![255; (size * size * 4) as usize]);
            icon.add_entry(IconDirEntry::encode_as_bmp(&image).unwrap());
        }
        icon.write(File::create(folder.path().join("Game.ico")).unwrap()).unwrap();
        let found = png(folder.path(), "7", &program);
        assert_eq!(IconImage::read_png(Cursor::new(found)).unwrap().width(), 48);
    }
}
