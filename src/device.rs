pub trait Device {
    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, data: u8, addr: u16);

    fn get_addr_bits_count(&self) -> u8;

    fn get_addr_space_size(&self) -> u16 {
        let addr_bits_count = self.get_addr_bits_count();
        2u8.pow(addr_bits_count as u32) as u16
    }
}

pub const SIZE_64K: usize = (u16::MAX as usize) + 1;
