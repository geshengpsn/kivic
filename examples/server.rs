use std::net::TcpListener;
use std::io::Read;

use kivic::data_type;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:9999").unwrap();
    println!("Server is running on port 9999");
    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let mut buffer = [0; 1024];
        let bytes_read = stream.read(&mut buffer).unwrap();
        buffer[..bytes_read-1].split(|&b| b == b'\n').for_each(|line| {
            let mut parts = line.splitn(2, |&b| b == b' ');
            let path = parts.next().unwrap();
            let payload = parts.next().unwrap();
            let timestap = u128::from_le_bytes(payload[..16].try_into().unwrap());
            let payload_type = payload[16];
            let payload_size = usize::from_le_bytes(payload[17..17+std::mem::size_of::<usize>()].try_into().unwrap());
            let payload_data = &payload[17+std::mem::size_of::<usize>()..17+std::mem::size_of::<usize>()+payload_size];
            print!("Path: {} Timestamp: {}", String::from_utf8_lossy(path), timestap);
            match payload_type {
                data_type::F64 => {
                    let payload = f64::from_le_bytes(payload_data.try_into().unwrap());
                    println!("f64 {}", payload);
                }
                data_type::VEC_F64 => {
                    let payload: Vec<f64> = payload_data
                        .chunks_exact(8)  // f64 是 8 字节
                        .map(|chunk| f64::from_le_bytes(chunk.try_into().unwrap()))
                        .collect();
                    println!("vec f64 {:?}", payload);
                }
                _ => {
                    println!("Unknown payload type: {}", payload_type);
                }
            }

            
        });
    }
}