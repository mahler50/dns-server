use std::time::{SystemTime, UNIX_EPOCH};

mod model;

pub use model::*;

fn simple_random() -> u16 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Get sys time error");
    let sec = duration.as_secs();

    (sec % 65535) as u16
}

pub fn ip_to_string(ip: &[u8]) -> String {
    ip.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(".")
}

pub struct ByteBuffer<'a> {
    inner: &'a [u8],
    read_idx: usize,
}

impl<'a> ByteBuffer<'a> {
    pub(crate) fn new(buffer: &'a [u8]) -> Self {
        Self {
            inner: buffer,
            read_idx: 0,
        }
    }

    pub(crate) fn read(&mut self, len: usize) -> &[u8] {
        assert!(self.read_idx + len <= self.inner.len());
        self.read_idx += len;
        &self.inner[self.read_idx - len..self.read_idx]
    }

    pub(crate) fn read_u8(&mut self) -> u8 {
        assert!(self.read_idx < self.inner.len());
        let start = self.read_idx;
        let end = self.read_idx + 1;
        self.read_idx = end;

        let bytes: [u8; 1] = self.inner[start..end].try_into().unwrap();
        u8::from_be_bytes(bytes)
    }

    pub(crate) fn read_u16(&mut self) -> u16 {
        assert!(self.read_idx + 2 <= self.inner.len());
        let start = self.read_idx;
        let end = self.read_idx + 2;
        self.read_idx = end;

        let bytes: [u8; 2] = self.inner[start..end].try_into().unwrap();
        u16::from_be_bytes(bytes)
    }

    pub(crate) fn read_u32(&mut self) -> u32 {
        assert!(self.read_idx + 4 <= self.inner.len());
        let start = self.read_idx;
        let end = self.read_idx + 4;
        self.read_idx = end;

        let bytes: [u8; 4] = self.inner[start..end].try_into().unwrap();
        u32::from_be_bytes(bytes)
    }

    /// Return current read idx.
    pub(crate) fn tell(&self) -> usize {
        self.read_idx
    }

    pub(crate) fn seek(&mut self, pos: usize) {
        self.read_idx = pos;
    }
}

#[cfg(test)]
mod tests {
    use crate::{ByteBuffer, ip_to_string};

    #[test]
    fn test_byte_buffer() {
        let array: Vec<u16> = vec![1, 2, 3, 4, 5];
        let bytes: Vec<u8> = array
            .iter()
            .flat_map(|x| x.to_be_bytes().into_iter())
            .collect();

        let mut byte_buffer = ByteBuffer::new(&bytes);
        let result: Vec<u16> = (0..array.len()).map(|_| byte_buffer.read_u16()).collect();

        assert_eq!(array, result);
    }

    #[test]
    fn test_ip_to_string() {
        let ip = vec![114, 115, 116, 117];
        assert_eq!(ip_to_string(&ip), "114.115.116.117".to_owned());
    }
}
