//! A file on a server, read in parts as they are needed. A jar lists its files at its end, and most of a big one is
//! textures and sounds, which Hopper doesn't read: of 100 MB it may need 1.

use std::io::{Error, Read, Result, Seek, SeekFrom};
use std::ops::Range;

/// The least asked for at once: smaller parts would take more requests than the bytes they save.
const PART: u64 = 1 << 20;
/// The most, for what is read in a row.
const MAX_PART: u64 = 4 << 20;

pub(crate) struct Remote<F> {
    size: u64,
    /// Asks the server for these bytes.
    fetch: F,
    at: u64,
    /// The part asked for last, and where it starts.
    part: Vec<u8>,
    start: u64,
    /// Whether a part didn't come. What was read then says nothing about the file.
    pub failed: bool,
}

impl<F: FnMut(Range<u64>) -> Option<Vec<u8>>> Remote<F> {
    pub fn new(size: u64, fetch: F) -> Self {
        Self { size, fetch, at: 0, part: Vec::new(), start: 0, failed: false }
    }

    /// Asks for the part that has the byte at `self.at`.
    fn next_part(&mut self) -> Result<()> {
        let last = self.part.len() as u64;
        let length = if last > 0 && self.at == self.start + last { (2 * last).clamp(PART, MAX_PART) } else { PART };
        // The end of a file is read backwards, so all of its last part is asked for at once.
        let start = self.at.min(self.size.saturating_sub(PART));
        let wanted = start..self.size.min(start + length);
        let length = wanted.end - wanted.start;
        match (self.fetch)(wanted).filter(|part| part.len() as u64 == length) {
            Some(part) => (self.part, self.start) = (part, start),
            None => {
                self.failed = true;
                return Err(Error::other("a part of the file didn't come"));
            }
        }
        Ok(())
    }
}

impl<F: FnMut(Range<u64>) -> Option<Vec<u8>>> Read for Remote<F> {
    fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        if self.at >= self.size {
            return Ok(0);
        }
        if self.at < self.start || self.at >= self.start + self.part.len() as u64 {
            self.next_part()?;
        }
        let read = (&self.part[(self.at - self.start) as usize..]).read(out)?;
        self.at += read as u64;
        Ok(read)
    }
}

impl<F> Seek for Remote<F> {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        let at = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.size.checked_add_signed(by),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
        };
        self.at = at.ok_or_else(|| Error::other("before the start of the file"))?;
        Ok(self.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mod_page::slim;
    use std::io::{Cursor, Write};
    use zip::CompressionMethod::Stored;

    /// A mod's jar of about 20 MB: textures between its classes, and a library it bundles.
    fn jar() -> Vec<u8> {
        let mut jar = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let mut add = |name: String, size: usize| {
            jar.start_file(name, zip::write::SimpleFileOptions::default().compression_method(Stored)).unwrap();
            jar.write_all(&vec![7; size]).unwrap();
        };
        (0..50).for_each(|i| add(format!("assets/demo/textures/{i}.png"), 200_000));
        (0..100).for_each(|i| add(format!("demo/Class{i}.class"), 3_000));
        (0..50).for_each(|i| add(format!("data/demo/{i}.nbt"), 200_000));
        add("fabric.mod.json".into(), 100);
        jar.finish().unwrap().into_inner()
    }

    fn part(file: &[u8], bytes: Range<u64>) -> Option<Vec<u8>> {
        file.get(bytes.start as usize..bytes.end as usize).map(<[u8]>::to_vec)
    }

    #[test]
    fn a_jar_is_slimmed_the_same_from_a_few_parts() {
        let jar = jar();
        let mut asked = Vec::new();
        let mut remote = Remote::new(jar.len() as u64, |bytes| {
            asked.push(bytes.end - bytes.start);
            part(&jar, bytes)
        });
        assert_eq!(slim(&mut remote).unwrap(), slim(Cursor::new(&jar)).unwrap());
        assert!(!remote.failed);
        assert!(asked.len() <= 3 && asked.iter().sum::<u64>() < jar.len() as u64 / 5, "{asked:?} of {}", jar.len());
    }

    #[test]
    fn a_file_reads_the_same_in_parts() {
        let file: Vec<u8> = (0..5 * PART + 123).map(|i| (i % 251) as u8).collect();
        let mut remote = Remote::new(file.len() as u64, |bytes| part(&file, bytes));
        let mut read = Vec::new();
        remote.read_to_end(&mut read).unwrap();
        assert!(read == file);
        for (to, at) in [
            (SeekFrom::End(-5), file.len() - 5),
            (SeekFrom::Start(PART - 2), PART as usize - 2),
            (SeekFrom::Current(PART as i64), 2 * PART as usize + 3),
        ] {
            let mut five = [0; 5];
            assert_eq!(remote.seek(to).unwrap(), at as u64);
            remote.read_exact(&mut five).unwrap();
            assert_eq!(five, file[at..at + 5]);
        }
        assert!(remote.seek(SeekFrom::Current(-(file.len() as i64) * 2)).is_err());
    }

    #[test]
    fn a_part_that_doesnt_come_is_told_from_a_broken_jar() {
        let jar = jar();
        // The list of files comes, then half a part.
        let mut left = 1;
        let mut remote = Remote::new(jar.len() as u64, |bytes| {
            left -= 1;
            part(&jar, if left < 0 { bytes.start..bytes.end - 1 } else { bytes })
        });
        assert!(slim(&mut remote).is_err() && remote.failed);
        let mut broken = Remote::new(3, |_| Some(b"jar".to_vec()));
        assert!(slim(&mut broken).is_err() && !broken.failed);
    }
}
