use std::net::UdpSocket;

use dns_server::{TYPE_A, build_query};

fn main() -> std::io::Result<()> {
    // bind udp socket
    let socket = UdpSocket::bind("0.0.0.0:0")?;

    let target = "8.8.8.8:53";
    let query = build_query("www.example.com", TYPE_A);

    // send query
    socket.send_to(&query, target)?;

    // receive response
    let mut buffer = [0u8; 512];
    let (size, src) = socket.recv_from(&mut buffer)?;
    println!(
        "Received {} bytes from {}: {:?}",
        size,
        src,
        &buffer[..size]
    );

    Ok(())
}
