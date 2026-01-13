use std::io::{self, BufWriter, Write};
use std::net::TcpStream;
use std::net::ToSocketAddrs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub enum AllData {
    String(String),
    F64(f64),
    VecF64(Vec<f64>),
    F32(f32),
    VecF32(Vec<f32>),
    Mat4F64([f64; 16]),
}

pub trait Data {
    type Payload: DataPayload;
    const TYPE: u8;
    fn payload(&self) -> &Self::Payload;
}

impl<T: Data> Data for &T {
    type Payload = T::Payload;
    const TYPE: u8 = T::TYPE;
    fn payload(&self) -> &Self::Payload {
        T::payload(self)
    }
}

impl Data for Vec<f64> {
    type Payload = Vec<f64>;
    const TYPE: u8 = data_type::VEC_F64;
    fn payload(&self) -> &Self::Payload {
        self
    }
}

pub mod data_type {
    pub const F64: u8 = 0b0000_0000;
    pub const VEC: u8 = 0b1000_0000;
    pub const VEC_F64: u8 = 0b1000_0000;
}

pub trait DataPayload {
    fn size(&self) -> usize;
    fn to_bytes(&self) -> &[u8];
}

impl<T: DataPayload> DataPayload for &T {
    fn size(&self) -> usize {
        T::size(self)
    }
    fn to_bytes(&self) -> &[u8] {
        T::to_bytes(self)
    }
}

impl<T: DataPayload> DataPayload for Vec<T> {
    fn size(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }
    fn to_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self.as_ptr() as *const u8,
                self.len() * std::mem::size_of::<T>()
            )
        }
    }
}

impl<T: DataPayload> DataPayload for &[T] {
    fn size(&self) -> usize {
        std::mem::size_of_val(*self)
    }
    fn to_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self.as_ptr() as *const u8,
                std::mem::size_of_val(*self)
            )
        }
    }
}

impl DataPayload for f32 {
    fn size(&self) -> usize {
        std::mem::size_of::<f32>()
    }
    #[inline]
    fn to_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self as *const f32 as *const u8,
                std::mem::size_of::<f32>()
            )
        }
    }
}

impl DataPayload for f64 {
    fn size(&self) -> usize {
        std::mem::size_of::<f64>()
    }
    #[inline]
    fn to_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self as *const f64 as *const u8,
                std::mem::size_of::<f64>()
            )
        }
    }
}

/// Thin client that keeps a TCP connection alive for repeated payload sends.
pub struct PayloadSender {
    stream: BufWriter<TcpStream>,
}

impl PayloadSender {
    /// Connects to the server and stores the `TcpStream` for reuse.
    pub fn connect<A: ToSocketAddrs>(server_addr: A) -> io::Result<Self> {
        let stream = TcpStream::connect(server_addr)?;
        Ok(Self { stream: BufWriter::new(stream) })
    }

    /// Sends the provided bytes over the existing TCP connection.
    pub fn log<T: Data>(&mut self, path: &str, data: T) -> io::Result<()> {
        // get nanotimestamp since UNIX_EPOCH
        let nanotimestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        self.stream.write_all(path.as_bytes())?;
        self.stream.write_all(b" ")?;
        self.stream.write_all(&nanotimestamp.to_le_bytes())?;
        self.stream.write_all(&[T::TYPE])?;
        self.stream.write_all(&data.payload().size().to_le_bytes())?;
        self.stream.write_all(data.payload().to_bytes())?;
        self.stream.write_all(b"\n")?;

        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_payloads_over_single_tcp_connection() {
        let payload_one = vec![1.0, 3.0, 3.0, 7.0];
        let payload_two = vec![4.0, 2.0, 0.0];

        let mut sender = PayloadSender::connect("127.0.0.1:9999").expect("connect sender");
        sender
            .log("/test/one", &payload_one)
            .expect("send first payload");
        sender
            .log("/test/two", &payload_two)
            .expect("send second payload");
        sender.flush().expect("flush sender");
    }
}