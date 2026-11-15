#![cfg_attr(not(feature = "std"), no_std)]
#![doc = include_str!("../README.md")]

/// Convert an array of `N` bytes into this type.
pub trait FromBytes<const N: usize> {
    /// Convert from the big endian bytes.
    fn from_be(bytes: [u8; N]) -> Self;
    /// Convert from the little endian bytes.
    fn from_le(bytes: [u8; N]) -> Self;
}

/// Convert this value into an array of the `N` bytes.
pub trait ToBytes<const N: usize> {
    /// Convert into big endian bytes.
    fn to_be(&self) -> [u8; N];
    /// Convert into little endian bytes.
    fn to_le(&self) -> [u8; N];
}

/// Read from the underlying source.
pub trait SimpleRead {
    /// Error type
    type Error;

    /// Reads bytes into the provided `buf` until it is full.
    fn read(&mut self, buf: &mut [u8]) -> Result<(), Self::Error>;

    /// Read `N` big endian bytes from the underlying source and convert into `T`.
    ///
    /// # Example:
    /// ```
    /// # use simpleport::{SimpleRead};
    /// # fn run<R: SimpleRead>(mut port: R) -> Result<(), std::io::Error> where std::io::Error: From<<R as SimpleRead>::Error> {
    /// let value: u32 = port.simple_read_be()?;
    /// # Ok(())
    /// # }
    /// ```
    fn simple_read_be<T: FromBytes<N>, const N: usize>(&mut self) -> Result<T, Self::Error> {
        let mut bytes = [0; N];
        Self::read(self, &mut bytes)?;
        Ok(T::from_be(bytes))
    }

    /// Read `N` little endian bytes from the underlying source and convert into `T`.
    ///
    /// # Example:
    /// ```
    /// # use simpleport::SimpleRead;
    /// # fn run<R: SimpleRead>(mut port: R) -> Result<(), std::io::Error> where std::io::Error: From<<R as SimpleRead>::Error> {
    /// let value: u32 = port.simple_read_le()?;
    /// # Ok(())
    /// # }
    /// ```
    fn simple_read_le<T: FromBytes<N>, const N: usize>(&mut self) -> Result<T, Self::Error> {
        let mut bytes = [0; N];
        Self::read(self, &mut bytes)?;
        Ok(T::from_le(bytes))
    }

    /// Read `u8` from the underlying source.
    ///
    /// Note that u8 doesn't have endianness.
    fn read_u8(&mut self) -> Result<u8, Self::Error> {
        self.simple_read_be()
    }

    /// Read `u16` from the underlying source using big endian.
    fn read_u16_be(&mut self) -> Result<u16, Self::Error> {
        self.simple_read_be()
    }

    /// Read `u32` from the underlying source using big endian.
    fn read_u32_be(&mut self) -> Result<u32, Self::Error> {
        self.simple_read_be()
    }

    /// Read `u16` from the underlying source using little endian.
    fn read_u16_le(&mut self) -> Result<u16, Self::Error> {
        self.simple_read_le()
    }

    /// Read `u32` from the underlying source using little endian.
    fn read_u32_le(&mut self) -> Result<u32, Self::Error> {
        self.simple_read_le()
    }
}

/// Write to the underlying source.
pub trait SimpleWrite {
    /// Error type
    type Error;

    /// Write from the `buf`.
    fn write(&mut self, buf: &[u8]) -> Result<(), Self::Error>;

    /// Write `T` which will result `N` big endian bytes.
    ///
    /// # Example:
    /// ```
    /// # use simpleport::SimpleWrite;
    /// # fn run<W: SimpleWrite>(mut port: W) -> Result<(), std::io::Error> where std::io::Error: From<<W as SimpleWrite>::Error> {
    /// port.simple_write_be(0u32)?;
    /// # Ok(())
    /// # }
    /// ```
    fn simple_write_be<T: ToBytes<N>, const N: usize>(
        &mut self,
        value: T,
    ) -> Result<(), Self::Error> {
        Self::write(self, &value.to_be())
    }

    /// Write `T` which will result `N` little endian bytes.
    ///
    /// # Example:
    /// ```
    /// # use simpleport::SimpleWrite;
    /// # fn run<W: SimpleWrite>(mut port: W) -> Result<(), std::io::Error> where std::io::Error: From<<W as SimpleWrite>::Error> {
    /// port.simple_write_le(0u32)?;
    /// # Ok(())
    /// # }
    /// ```
    fn simple_write_le<T: ToBytes<N>, const N: usize>(
        &mut self,
        value: T,
    ) -> Result<(), Self::Error> {
        Self::write(self, &value.to_le())
    }

    /// Write `u8` to the underlying source.
    ///
    /// Note that u8 doesn't have endianness.
    fn write_u8(&mut self, value: u8) -> Result<(), Self::Error> {
        self.simple_write_be(value)
    }

    /// Write `u16` to the underlying source as big endian bytes.
    fn write_u16_be(&mut self, value: u16) -> Result<(), Self::Error> {
        self.simple_write_be(value)
    }

    /// Write `u32` to the underlying source as big endian bytes.
    fn write_u32_be(&mut self, value: u32) -> Result<(), Self::Error> {
        self.simple_write_be(value)
    }

    /// Write `u16` to the underlying source as little endian bytes.
    fn write_u16_le(&mut self, value: u16) -> Result<(), Self::Error> {
        self.simple_write_le(value)
    }

    /// Write `u32` to the underlying source as little endian bytes.
    fn write_u32_le(&mut self, value: u32) -> Result<(), Self::Error> {
        self.simple_write_le(value)
    }
}

impl FromBytes<1> for u8 {
    fn from_be(bytes: [u8; 1]) -> Self {
        Self::from_be_bytes(bytes)
    }

    fn from_le(bytes: [u8; 1]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl ToBytes<1> for u8 {
    fn to_be(&self) -> [u8; 1] {
        self.to_be_bytes()
    }

    fn to_le(&self) -> [u8; 1] {
        self.to_le_bytes()
    }
}

impl FromBytes<2> for u16 {
    fn from_be(bytes: [u8; 2]) -> Self {
        Self::from_be_bytes(bytes)
    }

    fn from_le(bytes: [u8; 2]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl ToBytes<2> for u16 {
    fn to_be(&self) -> [u8; 2] {
        self.to_be_bytes()
    }

    fn to_le(&self) -> [u8; 2] {
        self.to_le_bytes()
    }
}

impl FromBytes<4> for u32 {
    fn from_be(bytes: [u8; 4]) -> Self {
        Self::from_be_bytes(bytes)
    }

    fn from_le(bytes: [u8; 4]) -> Self {
        Self::from_le_bytes(bytes)
    }
}

impl ToBytes<4> for u32 {
    fn to_be(&self) -> [u8; 4] {
        self.to_be_bytes()
    }

    fn to_le(&self) -> [u8; 4] {
        self.to_le_bytes()
    }
}

#[cfg(feature = "std")]
impl<T: std::io::Read> SimpleRead for T {
    type Error = std::io::Error;

    fn read(&mut self, buf: &mut [u8]) -> Result<(), Self::Error> {
        self.read_exact(buf).map_err(|e| e.into())
    }
}

#[cfg(feature = "std")]
impl<T: std::io::Write> SimpleWrite for T {
    type Error = std::io::Error;

    fn write(&mut self, buf: &[u8]) -> Result<(), Self::Error> {
        self.write_all(buf).map_err(|e| e.into())
    }
}
