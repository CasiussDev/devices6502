# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-05-07

### Added

- Initial release of devices6502
- `Ram<SIZE>` - Configurable random access memory device
- `Rom<SIZE>` - Read-only memory device
- `Mirror<T, N>` - Device mirroring for repeated address space mapping
- `Socket<ADDR_BITS>` - Hot-swappable device socket for runtime insertion/removal
- `Adjacent<T1, T2>` - Device composition for side-by-side address space allocation
- `ReadWrite<READ, WRITE>` - Asymmetric device routing (separate read/write targets)
- `Device` trait - Unified interface for all memory-mapped devices
- `size_const` module with common memory size constants (1K to 256K)
- Comprehensive documentation with examples
- 16+ unit tests covering all device types and edge cases
- Support for address wrapping in devices smaller than 16 bits

### Features

- Type-safe memory sizing with const generics
- Compile-time verification of device constraints
- Zero-copy device operations
- Panic-based error reporting for configuration issues
- Full doc-tests for all public APIs
