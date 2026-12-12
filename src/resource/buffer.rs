// use std::fs;

pub struct WadBuffer {
    pub data: Vec<u8>,
}

impl WadBuffer {
    #[cfg(test)]
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    // pub fn from_file(path: &str) -> Self {
    //     let data = std::fs::read(path).unwrap();
    //     Self { data }
    // }

    // pub fn parse_u8(&self, offset: usize) -> u8 {
    //     self.data[offset]
    // }

    pub fn parse_i16(&self, offset: usize) -> i16 {
        let bytes: [u8; 2] = self.data[offset..offset + 2].try_into().unwrap();
        i16::from_le_bytes(bytes)
    }

    pub fn parse_i32(&self, offset: usize) -> i32 {
        let bytes: [u8; 4] = self.data[offset..offset + 4].try_into().unwrap();
        i32::from_le_bytes(bytes)
    }

    pub fn parse_name(&self, offset: usize) -> String {
        let bytes = &self.data[offset..offset + 8];
        std::str::from_utf8(bytes)
            .unwrap_or("????")
            .to_string()
            .replace("\0", "")
    }

    pub fn parse_magic(&self, offset: usize) -> String {
        let bytes = &self.data[offset..offset + 4];
        std::str::from_utf8(bytes).unwrap_or("????").to_string()
    }
}
