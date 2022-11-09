use super::ram::Ram;
use super::device::Device;

#[derive(Default)]
struct Rom<const ADDR_BIT_COUNT: u8, const SIZE: usize> {
    internal: Ram<ADDR_BIT_COUNT, SIZE>,
}

impl<const ADDR_BIT_COUNT: u8, const SIZE: usize> Rom<ADDR_BIT_COUNT, SIZE> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_with_data(data: &[u8]) -> Self {
        Self {
            internal: Ram::<ADDR_BIT_COUNT, SIZE>::new_with_data(data)
        }
    }
}

impl<const ADDR_BIT_COUNT: u8, const SIZE: usize> Device for Rom<ADDR_BIT_COUNT, SIZE> {
    fn read(&self, addr: u16) -> u8 {
        self.internal.read(addr)
    }

    fn write(&mut self, _data: u8, _addr: u16) {

    }

    fn get_addr_bits_count(&self) -> u8 {
        self.internal.get_addr_bits_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn createrom_write_writesignored() {
        let mut rom = Rom::<4, 16>::new();

        for i in 0u16..16 {
            rom.write(i as u8, i);
        }

        for i in 0u16..16 {
            assert_eq!(rom.internal.read(i), 0);
        }
    }
}