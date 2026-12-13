use std::{
    collections::hash_map::DefaultHasher,
    fs::File,
    hash::Hasher,
    io::{self, Seek, SeekFrom},
};

pub const CHUNK: usize = 8192;

fn fingerprint(
    file: &mut File,
    size: usize,
    read: &mut impl FnMut(&mut File, &mut [u8]) -> io::Result<()>,
) -> io::Result<u64> {
    let mut hasher = DefaultHasher::new();
    let mut remaining = size;
    let mut buffer = [0u8; CHUNK];
    while remaining != 0 {
        let count = remaining.min(CHUNK);
        read(file, &mut buffer[..count])?;
        hasher.write(&buffer[..count]);
        remaining -= count;
    }
    file.seek(SeekFrom::Start(0))?;
    Ok(hasher.finish())
}

/// Sample and full hashes reject mismatches. Only exact byte equality verifies a match.
pub fn equal(
    left: &mut File,
    right: &mut File,
    size: usize,
    sample: usize,
    read: &mut impl FnMut(&mut File, &mut [u8]) -> io::Result<()>,
) -> io::Result<bool> {
    // A representative may have been used by an earlier comparison.
    left.rewind()?;
    right.rewind()?;
    if sample > 0 && fingerprint(left, sample, read)? != fingerprint(right, sample, read)? {
        return Ok(false);
    }
    if fingerprint(left, size, read)? != fingerprint(right, size, read)? {
        return Ok(false);
    }
    let mut a = [0u8; CHUNK];
    let mut b = [0u8; CHUNK];
    let mut remaining = size;
    while remaining > 0 {
        let count = remaining.min(CHUNK);
        read(left, &mut a[..count])?;
        read(right, &mut b[..count])?;
        if a[..count] != b[..count] {
            return Ok(false);
        }
        remaining -= count;
    }
    Ok(true)
}
