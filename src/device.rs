pub trait Device {
    fn new_with_data(data: &[u8]) -> Self
    where
        Self: Sized;
    fn init_data(&mut self, data: &[u8]);

    fn read(&self, addr: u16) -> u8;
    fn write(&mut self, data: u8, addr: u16);

    fn get_addr_space_size() -> u32
    where
        Self: Sized;

    fn get_addr_bits_count() -> u8
    where
        Self: Sized,
    {
        let addr_space_size = Self::get_addr_space_size();
        addr_space_size.ilog2() as u8
    }

    fn get_addr_space_size_dyn(&self) -> u32;

    fn get_addr_bits_count_dyn(&self) -> u8 {
        let addr_space_size = self.get_addr_space_size_dyn();
        addr_space_size.ilog2() as u8
    }

    fn is_connected(&self) -> bool {
        true
    }
}

pub const SIZE_64K: usize = (u16::MAX as usize) + 1;
