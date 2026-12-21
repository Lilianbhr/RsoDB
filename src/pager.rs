use std::{fs::File, io::{Error, ErrorKind::InvalidData, Result, Write}, os::unix::fs::FileExt, path::Path};

const PAGE_SIZE: u64 = 4096; // in bytes
const MAGIC_BYTES: &[u8] = &[82, 115, 111, 68, 66];

pub struct Pager {
    db_file: File
}

impl Pager {
    pub fn new(file_path: &Path) -> Result<Self> {
        let mut db_file = File::create(file_path)?;
        if db_file.metadata()?.len() == 0 {
            db_file.set_len(PAGE_SIZE)?;
            db_file.write_all(MAGIC_BYTES)?;
        } else {
            let buf: &mut [u8] = &mut [0; 5];
            db_file.read_exact_at(buf, 0)?;
            if buf != MAGIC_BYTES {
                return Err(Error::new(InvalidData, "The file should be an RsoDB file."));
            }
        }
        Ok(Self { db_file })
    }
}