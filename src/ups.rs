use crate::error::UpsError;
// First fourbytes should be 0x55 0x50 0x53 0x31 (“UPS1” in ASCII)
//
#[derive(Debug, Eq, PartialEq)]
pub struct UpsPatch {
    pub original_size: u32,
    pub patched_size: u32,
    pub patch_data: Vec<(u64, Vec<u8>)>,
    pub source_crc32: u32,
    pub target_crc32: u32,
    pub patch_crc32: u32,
}

impl UpsPatch {
    const HEADER: [u8; 4] = [85, 80, 83, 49];

    pub fn load(content: &Vec<u8>) -> Result<UpsPatch, UpsError> {
        if content[..4] != UpsPatch::HEADER {
            return Err(UpsError::NotAUpsFile);
        }
        let len = content.len();

        Err(UpsError::NotAUpsFile)
    }
}
