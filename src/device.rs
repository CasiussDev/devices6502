pub trait Device {
    fn init_data(&mut self, data: &[u8]);

    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, data: u8, addr: u16);

    fn get_addr_bits_count() -> u8 {
        let addr_space_size = Self::get_addr_space_size();
        addr_space_size.ilog2() as u8
    }

    fn get_addr_space_size() -> u32;
}

pub const SIZE_64K: usize = (u16::MAX as usize) + 1;
