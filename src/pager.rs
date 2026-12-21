use std::{fs::File, io::{Error, ErrorKind::InvalidData, Result}, os::unix::fs::FileExt, path::Path};

const PAGE_SIZE: u64 = 4096; // in bytes
const MAGIC_BYTES: &[u8] = &[82, 115, 111, 68, 66];

struct PageId(u64);

enum PageKind {
    Meta,
    Slotted(PageId),
    Free(PageId)
}

pub struct Pager {
    db_file: File
}

impl Pager {
    pub fn new(file_path: &Path) -> Result<Self> {
        let db_file = File::create(file_path)?;
        // is a new file
        if db_file.metadata()?.len() == 0 {
            db_file.set_len(PAGE_SIZE)?;
            db_file.write_all_at(MAGIC_BYTES, 0)?;
            db_file.write_all_at(&PAGE_SIZE.to_be_bytes(), MAGIC_BYTES.len() as u64)?;
        } 
        // is a given file
        else {
            // magic bytes
            let mb_buf: &mut [u8] = &mut [0; MAGIC_BYTES.len()];
            db_file.read_exact_at(mb_buf, 0)?;
            if mb_buf != MAGIC_BYTES {
                return Err(Error::new(InvalidData, "The file should be an RsoDB file."));
            }
            // architecture
            let ps_buf: &mut [u8] = &mut [0; size_of_val(&PAGE_SIZE)];
            db_file.read_exact_at(ps_buf, MAGIC_BYTES.len() as u64)?;
            if ps_buf != PAGE_SIZE.to_be_bytes() {
                return Err(Error::new(InvalidData, "The file doesn't have the good architecture."));
            }
        }
        Ok(Self { db_file })
    }
}