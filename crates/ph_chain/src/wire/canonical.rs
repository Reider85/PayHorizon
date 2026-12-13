//! Канонические примитивы: big-endian writer/reader с проверками границ.

use super::{Extension, WireError};

#[derive(Debug, Default)]
pub(crate) struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn put_u8(&mut self, value: u8) {
        self.buf.push(value);
    }

    pub(crate) fn put_u16(&mut self, value: u16) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    pub(crate) fn put_u32(&mut self, value: u32) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    pub(crate) fn put_u64(&mut self, value: u64) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    pub(crate) fn put_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub(crate) fn put_len_prefixed_u16(&mut self, bytes: &[u8]) -> Result<(), WireError> {
        let len = u16::try_from(bytes.len()).map_err(|_| WireError::LengthTooLarge(bytes.len()))?;
        self.put_u16(len);
        self.put_bytes(bytes);
        Ok(())
    }

    pub(crate) fn put_extensions(&mut self, extensions: &[Extension]) -> Result<(), WireError> {
        let count = u16::try_from(extensions.len())
            .map_err(|_| WireError::LengthTooLarge(extensions.len()))?;
        self.put_u16(count);
        for ext in extensions {
            self.put_u16(ext.tag);
            let len = u32::try_from(ext.value.len())
                .map_err(|_| WireError::LengthTooLarge(ext.value.len()))?;
            self.put_u32(len);
            self.put_bytes(&ext.value);
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        self.buf
    }
}

#[derive(Debug)]
pub(crate) struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub(crate) fn take(&mut self, len: usize) -> Result<&'a [u8], WireError> {
        let end = self.pos.checked_add(len).ok_or(WireError::Truncated)?;
        let slice = self.buf.get(self.pos..end).ok_or(WireError::Truncated)?;
        self.pos = end;
        Ok(slice)
    }

    pub(crate) fn get_u8(&mut self) -> Result<u8, WireError> {
        Ok(self.take(1)?[0])
    }

    pub(crate) fn get_u16(&mut self) -> Result<u16, WireError> {
        let b: [u8; 2] = self.get_array()?;
        Ok(u16::from_be_bytes(b))
    }

    pub(crate) fn get_u32(&mut self) -> Result<u32, WireError> {
        let b: [u8; 4] = self.get_array()?;
        Ok(u32::from_be_bytes(b))
    }

    pub(crate) fn get_u64(&mut self) -> Result<u64, WireError> {
        let b: [u8; 8] = self.get_array()?;
        Ok(u64::from_be_bytes(b))
    }

    pub(crate) fn get_array<const N: usize>(&mut self) -> Result<[u8; N], WireError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    pub(crate) fn get_len_prefixed_u16(&mut self) -> Result<&'a [u8], WireError> {
        let len = usize::from(self.get_u16()?);
        self.take(len)
    }

    pub(crate) fn get_extensions(&mut self) -> Result<Vec<Extension>, WireError> {
        let count = usize::from(self.get_u16()?);
        let mut extensions = Vec::new();
        for _ in 0..count {
            let tag = self.get_u16()?;
            let len = usize::try_from(self.get_u32()?).map_err(|_| WireError::LengthTooLarge(0))?;
            let value = self.take(len)?.to_vec();
            extensions.push(Extension { tag, value });
        }
        Ok(extensions)
    }

    pub(crate) fn finish(self) -> Result<(), WireError> {
        if self.pos == self.buf.len() {
            Ok(())
        } else {
            Err(WireError::TrailingBytes)
        }
    }
}

/// Проверка каноничности расширений: тэги уникальны и строго возрастают (§5).
pub(crate) fn validate_extensions(extensions: &[Extension]) -> Result<(), WireError> {
    let mut previous: Option<u16> = None;
    for ext in extensions {
        if let Some(prev) = previous {
            if ext.tag == prev {
                return Err(WireError::DuplicateExtensionTag(ext.tag));
            }
            if ext.tag < prev {
                return Err(WireError::NonCanonicalExtension);
            }
        }
        previous = Some(ext.tag);
    }
    Ok(())
}
