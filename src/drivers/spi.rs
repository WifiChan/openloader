use crate::drivers::{readl, writel, StatelessDriver};
use crate::err::{Error, SpiError};

const SPI_BASE: usize = 0x01407000;

const SPI_CTRL: usize = SPI_BASE + 0x00;
const SPI_INT_STATUS: usize = SPI_BASE + 0x04;
const SPI_CLK_CFG: usize = SPI_BASE + 0x08;
const SPI_RESET: usize = SPI_BASE + 0x0C;
const SPI_CMD_CFG1: usize = SPI_BASE + 0x10;
const SPI_CMD_CFG2: usize = SPI_BASE + 0x14;
const SPI_DATA_LEN: usize = SPI_BASE + 0x18;
const SPI_ADDR: usize = SPI_BASE + 0x1C;
const SPI_OPCODE: usize = SPI_BASE + 0x20;
const SPI_RAW_INT: usize = SPI_BASE + 0x2C;
const SPI_INT_CLR: usize = SPI_BASE + 0x30;
const SPI_FIFO_STATUS: usize = SPI_BASE + 0x34;
const SPI_FIFO: usize = SPI_BASE + 0x38;

// Standard SPI Opcodes
pub const OPCODE_READ_ID: u8 = 0x9F;
pub const OPCODE_READ_CACHE: u8 = 0x03;
pub const OPCODE_PAGE_READ: u8 = 0x13;
pub const OPCODE_GET_FEATURE: u8 = 0x0F;
pub const OPCODE_WRITE_ENABLE: u8 = 0x06;

pub const PAGE_SIZE: usize = 2048;

pub struct SpiNand;

impl SpiNand {
    unsafe fn wait_idle() -> Result<(), SpiError> {
        let mut retries = 100_000;
        unsafe {
            while (readl(SPI_RAW_INT) & 0x01) == 0 {
                retries -= 1;
                if retries == 0 {
                    return Err(SpiError::Timeout);
                }
            }
            writel(SPI_INT_CLR, 0xFF);
        }
        Ok(())
    }

    unsafe fn reset_controller() {
        unsafe {
            writel(SPI_RESET, readl(SPI_RESET) | 0xC440);
            writel(SPI_INT_CLR, 0xFF);
        }
    }

    /// Read Flash ID (Opcode 0x9F)
    pub unsafe fn read_id(&self) -> Result<[u8; 3], Error> {
        let mut id = [0u8; 3];
        unsafe {
            Self::reset_controller();

            writel(SPI_OPCODE, OPCODE_READ_ID as usize);
            writel(SPI_DATA_LEN, 2); // 3 bytes (0-indexed len)
            writel(SPI_ADDR, 0);
            writel(SPI_CMD_CFG1, 0);
            writel(SPI_CMD_CFG2, 0);

            Self::wait_idle()?;

            let mut count = 0;
            let mut retries = 100_000;
            while count < 3 {
                let fifo_stat = readl(SPI_FIFO_STATUS);
                if (fifo_stat & 0x1F00) != 0 {
                    let word = readl(SPI_FIFO);
                    let bytes = word.to_le_bytes();
                    for b in bytes {
                        if count < 3 {
                            id[count] = b;
                            count += 1;
                        }
                    }
                } else {
                    retries -= 1;
                    if retries == 0 {
                        return Err(Error::SPI(SpiError::Timeout));
                    }
                }
            }
        }
        Ok(id)
    }

    /// Query SPI NAND Status Register (Opcode 0x0F)
    pub unsafe fn get_feature(&self, feature_addr: u8) -> Result<u8, Error> {
        unsafe {
            Self::reset_controller();

            writel(SPI_OPCODE, OPCODE_GET_FEATURE as usize);
            writel(SPI_DATA_LEN, 0); // 1 byte
            writel(SPI_ADDR, feature_addr as usize);
            writel(SPI_CMD_CFG1, 0);
            writel(SPI_CMD_CFG2, 0);

            Self::wait_idle()?;

            let mut retries = 100_000;
            while (readl(SPI_FIFO_STATUS) & 0x1F00) == 0 {
                retries -= 1;
                if retries == 0 {
                    return Err(Error::SPI(SpiError::Timeout));
                }
            }
            Ok((readl(SPI_FIFO) & 0xFF) as u8)
        }
    }

    /// Load Page from NAND Flash Array into Cache (Opcode 0x13)
    pub unsafe fn page_read_to_cache(&self, page_addr: u32) -> Result<(), Error> {
        unsafe {
            Self::reset_controller();

            writel(SPI_OPCODE, OPCODE_PAGE_READ as usize);
            writel(SPI_DATA_LEN, 0);
            writel(SPI_ADDR, page_addr as usize);
            writel(SPI_CMD_CFG1, 0x00020113);
            writel(SPI_CMD_CFG2, 0);

            Self::wait_idle()?;

            // Poll Status Register (0xC0) until Operation In Progress (OIP, bit 0) is clear
            let mut retries = 100_000;
            loop {
                let status = self.get_feature(0xC0)?;
                if (status & 0x01) == 0 {
                    break;
                }
                retries -= 1;
                if retries == 0 {
                    return Err(Error::SPI(SpiError::Timeout));
                }
            }
        }
        Ok(())
    }

    /// Read Data from Cache into Buffer (Opcode 0x03)
    pub unsafe fn read_from_cache(&self, column_addr: u16, buf: &mut [u8]) -> Result<(), Error> {
        if buf.is_empty() {
            return Ok(());
        }

        unsafe {
            Self::reset_controller();

            writel(SPI_OPCODE, OPCODE_READ_CACHE as usize);
            writel(SPI_DATA_LEN, buf.len() - 1);
            writel(SPI_ADDR, column_addr as usize | 0x4000); // Select Data / Cache Offset
            writel(SPI_CMD_CFG1, 0x01010103);
            writel(SPI_CMD_CFG2, 0);

            Self::wait_idle()?;

            let mut idx = 0;
            let mut retries = 100_000;
            while idx < buf.len() {
                let fifo_stat = readl(SPI_FIFO_STATUS);
                if (fifo_stat & 0x1F00) != 0 {
                    let word = readl(SPI_FIFO);
                    let bytes = word.to_le_bytes();
                    for b in bytes {
                        if idx < buf.len() {
                            buf[idx] = b;
                            idx += 1;
                        }
                    }
                } else {
                    retries -= 1;
                    if retries == 0 {
                        return Err(Error::SPI(SpiError::Timeout));
                    }
                }
            }
        }
        Ok(())
    }

    /// High-level SPI NAND Page Read (Load to cache -> Transfer to RAM)
    pub unsafe fn read_page(&self, page_addr: u32, buf: &mut [u8]) -> Result<(), Error> {
        self.page_read_to_cache(page_addr)?;
        self.read_from_cache(0, buf)
    }
}

impl StatelessDriver for SpiNand {
    unsafe fn init() -> Self {
        unsafe {
            // Clock enable & Controller Reset
            if (readl(SPI_CLK_CFG) & 0x02) == 0 {
                writel(SPI_CLK_CFG, readl(SPI_CLK_CFG) | 0x01);
                writel(SPI_RESET, readl(SPI_RESET) | 0x10000);
            }
            Self
        }
    }
}
