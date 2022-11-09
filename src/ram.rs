use super::device::Device;

pub struct Ram<const ADDR_BIT_COUNT: u8, const SIZE: usize> {
    data: [u8; SIZE],
}

impl<const ADDR_BIT_COUNT: u8, const SIZE: usize> Ram<ADDR_BIT_COUNT, SIZE> {
    fn get_data_index(addr: u16) -> usize {
        if ADDR_BIT_COUNT < 16 {
            let mask = !(0xFFFFu16 << ADDR_BIT_COUNT);
            (addr & mask) as usize
        } else {
            addr as usize
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_with_data(data: &[u8]) -> Self {
        let mut new_ram = Self::default();
        new_ram.data.clone_from_slice(data);
        new_ram
    }
}

impl<const ADDR_BIT_COUNT: u8, const SIZE: usize> Default for Ram<ADDR_BIT_COUNT, SIZE> {
    fn default() -> Self {
        Self { data: [0; SIZE] }
    }
}

impl<const ADDR_BIT_COUNT: u8, const SIZE: usize> Device for Ram<ADDR_BIT_COUNT, SIZE> {
    fn read(&self, addr: u16) -> u8 {
        let index = Self::get_data_index(addr);
        // SAFETY: We have just fixed any out of bounds index with get_data_index
        unsafe { *self.data.get_unchecked(index) }
    }

    fn write(&mut self, data: u8, addr: u16) {
        let index = Self::get_data_index(addr);
        // SAFETY: We have just fixed any out of bounds index with get_data_index
        unsafe {
            *self.data.get_unchecked_mut(index) = data;
        }
    }

    fn get_addr_bits_count(&self) -> u8 {
        ADDR_BIT_COUNT as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn createnewram_allzeros() {
        let ram = Ram::<16, { u16::MAX as usize }>::new();

        for x in ram.data {
            assert_eq!(x, 0);
        }
    }

    #[test]
    fn createnewram_fillwithdata_datacorrect() {
        let mut ram = Ram::<16, { u16::MAX as usize }>::new();

        for i in 0..u16::MAX {
            ram.write(i as u8, i);
        }

        for i in 0..u16::MAX {
            assert_eq!(ram.read(i), i as u8, "\nerror at {}", i);
        }


        let mut ram = Ram::<5, 32>::new();

        for i in (u16::MAX-32)..u16::MAX {
            ram.write(i as u8, i);
        }

        for i in (u16::MAX-32)..u16::MAX {
            assert_eq!(ram.read(i), i as u8, "\nerror at {}", i);
        }
    }

    #[test]
    fn createnewsmallram_readwrite_nooutofbounds() {
        let ram = Ram::<4, 16>::new();

        for i in 0..u16::MAX {
            let index = Ram::<4, 16>::get_data_index(i);
            assert_eq!(ram.data[index], 0);
        }

        let ram = Ram::<5, 32>::new();

        for i in 0..u16::MAX {
            let index = Ram::<5, 32>::get_data_index(i);
            assert_eq!(ram.data[index], 0);
        }
    }
}
