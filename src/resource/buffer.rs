pub struct WadBuffer {
    pub data: Vec<u8>,
}

impl WadBuffer {
    pub fn parse_u8(&self, offset: usize) -> u8 {
        self.data[offset]
    }

    pub fn parse_i16(&self, offset: usize) -> i16 {
        let bytes: [u8; 2] = self.data[offset..offset + 2].try_into().unwrap();
        i16::from_le_bytes(bytes)
    }

    pub fn parse_u32(&self, offset: usize) -> u32 {
        let bytes: [u8; 4] = self.data[offset..offset + 4].try_into().unwrap();
        u32::from_le_bytes(bytes)
    }

    pub fn parse_name(&self, offset: usize) -> String {
        let bytes = &self.data[offset..offset + 8];
        std::str::from_utf8(bytes).unwrap_or("????").to_string()
    }

    pub fn parse_magic(&self, offset: usize) -> String {
        let bytes = &self.data[offset..offset + 4];
        std::str::from_utf8(bytes).unwrap_or("????").to_string()
    }
}
