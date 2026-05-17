# Changelog

## [0.1.0] - 2026-05-07

### Added

#### Device Implementations
- `Ram<SIZE>` - Generic, configurable random access memory device with power-of-2 sizing
- `Rom<SIZE>` - Read-only memory device; writes are silently ignored
- `Mirror<T, N>` - Device mirroring for repeating address space mapping
- `Socket<ADDR_BITS>` - Hot-swappable device socket for runtime device insertion/removal
- `Adjacent<T1, T2>` - Side-by-side device composition for address space allocation
- `ReadWrite<READ, WRITE>` - Asymmetric device routing for separate read/write targets

#### Device Trait & Core
- `Device` trait - Unified interface for all memory-mapped devices
- Address space size constraints (powers of 2, up to 64KB per device)
- Automatic address wrapping for devices smaller than 16 bits
- Type-safe const generics for compile-time device configuration

#### Memory Size Constants
- `size_const` module with common constants (1K to 256K)
- Support for composing multiple sized devices into complete memory maps

#### Testing & Validation
- 16+ unit tests covering all device types and edge cases
- Comprehensive test coverage for device mirroring and composition
- Validation of panic conditions (invalid sizes, socket mismatches)
- Address wrapping verification

#### Documentation
- Comprehensive README with device examples and architecture overview
- Quick-start guide with composable memory map patterns
- Device trait documentation and usage patterns
- Panic behavior documentation

#### Dual Licensing
- Licensed under MIT or Apache-2.0

### Technical Details

- Written in Rust 2021 edition
- Type-safe memory mapping using const generics
- Zero-copy device operations
- Modular architecture separating device concerns:
  - Individual device implementations (Ram, Rom, Mirror, Socket, Adjacent, ReadWrite)
  - Device trait for unified interface
  - Size constants for standard memory layouts
- Full panic-based error reporting for configuration issues

### Known Limitations

- Device sizes limited to powers of 2
- Maximum addressable space per composition: 64KB (16-bit addressing)
- Socket requires pre-allocated device type at compile time

[0.1.0]: https://github.com/CasiussDev/devices6502/releases/tag/v0.1.0
