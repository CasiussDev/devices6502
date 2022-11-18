use super::device;
use super::device::Device;

pub struct Ram<const SIZE: usize> {
    data: [u8; SIZE],
}

impl<const SIZE: usize> Ram<SIZE> {
    fn get_data_index(addr: u16) -> usize {
        if Self::get_addr_bits_count() < 16 {
            let mask = !(0xFFFFu16 << Self::get_addr_bits_count());
            (addr & mask) as usize
        } else {
            addr as usize
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub const fn get_bits_count() -> u8 {
        SIZE.ilog2() as u8
    }

    pub const fn get_size() -> u32 {
        SIZE as u32
    }
}

impl<const SIZE: usize> Default for Ram<SIZE> {
    fn default() -> Self {
        // Shame we cannot have this as compile-time...
        assert!(Self::get_size() > 0, "Ram size must be at least 1 byte");
        assert!(
            (Self::get_size() as usize) <= device::SIZE_64K,
            "Ram size must be addressable with at most 16 bit"
        );
        assert_eq!(
            2usize.pow(Self::get_addr_bits_count() as u32),
            Self::get_size() as usize,
            "Ram size must be a power of 2"
        );
        Self { data: [0; SIZE] }
    }
}

impl<const SIZE: usize> Device for Ram<SIZE> {
    fn new_with_data(data: &[u8]) -> Self {
        let mut new_ram = Self::default();
        new_ram.init_data(data);
        new_ram
    }

    fn init_data(&mut self, data: &[u8]) {
        self.data.copy_from_slice(data);
    }

    fn cache_current_read_data(&self, destination: &mut [u8]) {
        destination.copy_from_slice(&self.data);
    }

    fn read(&self, addr: u16) -> u8 {
        let index = Self::get_data_index(addr);
        self.data[index]
    }

    fn write(&mut self, data: u8, addr: u16) {
        let index = Self::get_data_index(addr);
        self.data[index] = data;
    }

    fn get_addr_space_size() -> u32 {
        Ram::<SIZE>::get_size() as u32
    }

    fn get_addr_bits_count_dyn(&self) -> u8 {
        Ram::<SIZE>::get_bits_count()
    }

    fn get_addr_space_size_dyn(&self) -> u32 {
        Ram::<SIZE>::get_size() as u32
    }

    fn get_addr_bits_count() -> u8 {
        Ram::<SIZE>::get_bits_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn createnewram_allzeros() {
        let ram = Ram::<{ device::SIZE_64K }>::new();

        for x in ram.data {
            assert_eq!(x, 0);
        }
    }

    #[test]
    fn createnewram_initdata_datacorrect() {
        let mut ram = Ram::<{ device::SIZE_64K }>::new();

        let data: Vec<_> = (0usize..device::SIZE_64K as usize)
            .map(|x| x as u8)
            .collect();

        ram.init_data(&data[..]);

        for i in 0..u16::MAX {
            assert_eq!(ram.read(i), i as u8, "\nerroneous data at {}", i);
        }

        let mut ram = Ram::<32>::new();

        ram.init_data(&data[..32]);

        for i in 0..32 {
            assert_eq!(ram.read(i), i as u8, "\nerroneous data at {}", i);
        }
    }

    #[test]
    fn createnewram_fillwithdata_datacorrect() {
        let mut ram = Ram::<{ device::SIZE_64K }>::new();

        for i in 0..u16::MAX {
            ram.write(i as u8, i);
        }

        for i in 0..u16::MAX {
            assert_eq!(ram.read(i), i as u8, "\nerroneous data at {}", i);
        }

        let mut ram = Ram::<32>::new();

        for i in 0..u16::MAX {
            ram.write(i as u8, i);
        }

        for i in (u16::MAX - 32)..u16::MAX {
            assert_eq!(ram.read(i), i as u8, "\nerroneous data at {}", i);
        }
    }

    #[test]
    fn createnewsmallram_readwrite_nooutofbounds() {
        let ram = Ram::<16>::new();

        for i in 0..u16::MAX {
            let index = Ram::<16>::get_data_index(i);
            assert_eq!(ram.data[index], 0);
        }

        let ram = Ram::<32>::new();

        for i in 0..u16::MAX {
            let index = Ram::<32>::get_data_index(i);
            assert_eq!(ram.data[index], 0);
        }
    }

    #[test]
    #[should_panic(expected = "Ram size must be at least 1 byte")]
    fn createemptyram_panics() {
        let _ = Ram::<0>::new();
    }

    #[test]
    #[should_panic(expected = "Ram size must be addressable with at most 16 bit")]
    fn createtoobigram_panics() {
        let _ = Ram::<{ 2usize.pow(16) + 1 }>::new();
    }

    #[test]
    #[should_panic(expected = "Ram size must be a power of 2")]
    fn createnotpowe2ram_panics() {
        let _ = Ram::<{ device::SIZE_64K - 1 }>::new();
    }
}
