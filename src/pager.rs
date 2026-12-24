use std::{
    fs::{File, OpenOptions}, io::{Error, ErrorKind::InvalidData, Result}, os::unix::fs::FileExt, path::Path,
};

// general settings
const PAGE_SIZE: u64 = 4096; // in bytes

// metadata page
const MAGIC_BYTES: &[u8] = &[82, 115, 111, 68, 66];
const OFFSET_PAGE_SIZE: u64 = MAGIC_BYTES.len() as u64;
const OFFSET_NB_PAGES: u64 = OFFSET_PAGE_SIZE + size_of_val(&PAGE_SIZE) as u64;
const OFFSET_TOP_FREE_PAGE: u64 = OFFSET_NB_PAGES + size_of::<u64>() as u64;

// other pages
const FREE_PAGE: &[u8] = &[70, 82, 69, 69];
const OFFSET_NEXT_FREE_PAGE: u64 = size_of_val(FREE_PAGE) as u64;
const SLOTTED_PAGE: &[u8] = &[83, 76, 79, 84];

pub struct Pager {
    db_file: File,
}

impl Pager {
    pub fn new(file_path: &Path) -> Result<Self> {
        let db_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(file_path)?;
        // is a new file
        if db_file.metadata()?.len() == 0 {
            db_file.set_len(PAGE_SIZE)?;
            db_file.write_all_at(MAGIC_BYTES, 0)?;
            db_file.write_all_at(&PAGE_SIZE.to_be_bytes(), OFFSET_PAGE_SIZE)?;
            db_file.write_all_at(&(1 as u64).to_be_bytes(), OFFSET_NB_PAGES)?; // Page 0 (metadata) counted in
            db_file.write_all_at(&u64::MAX.to_be_bytes(), OFFSET_TOP_FREE_PAGE)?;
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
            db_file.read_exact_at(ps_buf, OFFSET_PAGE_SIZE)?;
            if ps_buf != PAGE_SIZE.to_be_bytes() {
                return Err(Error::new(
                    InvalidData,
                    "The file doesn't have the good architecture.",
                ));
            }
        }

        Ok(Self { db_file })
    }

    pub fn add_empty_page(&mut self) -> Result<()> {
        // make the file bigger
        let new_file_length = self.db_file.metadata()?.len() + PAGE_SIZE;
        self.db_file.set_len(new_file_length)?;

        // set the new page as FREE
        let buf: &mut [u8; 8] = &mut [0; size_of::<u64>()];
        self.db_file.read_exact_at(buf, OFFSET_NB_PAGES)?;
        let new_nb_pages: u64 = new_file_length / PAGE_SIZE; // with Page 0 counted in
        let new_page_id: u64 = new_nb_pages - 1;
        let new_page_offset = new_page_id * PAGE_SIZE;
        self.db_file.write_all_at(FREE_PAGE, new_page_offset)?;

        // update the link list of free pages
        let next_free_page_id: &mut [u8; 8] = &mut [0; size_of::<u64>()];
        self.db_file
            .read_exact_at(next_free_page_id, OFFSET_TOP_FREE_PAGE)?;
        self.db_file
            .write_all_at(next_free_page_id, new_page_offset + OFFSET_NEXT_FREE_PAGE)?;
        self.db_file
            .write_all_at(&new_page_id.to_be_bytes(), OFFSET_TOP_FREE_PAGE)?;
        self.db_file
            .write_all_at(&new_nb_pages.to_be_bytes(), OFFSET_NB_PAGES)?;

        self.db_file.sync_all()?;
        Ok(())
    }
}
