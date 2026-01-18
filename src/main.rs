use std::net::UdpSocket;

use dns_server::{DnsPacket, TYPE_A, build_query, ip_to_string};

fn main() -> std::io::Result<()> {
    // bind udp socket
    let socket = UdpSocket::bind("0.0.0.0:0")?;

    let target = "8.8.8.8:53";
    let query = build_query("www.example.com", TYPE_A);

    // send query
    socket.send_to(&query, target)?;

    // receive response
    let mut buffer = [0u8; 512];
    let (size, _src) = socket.recv_from(&mut buffer)?;

    let ip = DnsPacket::from_bytes(&buffer[..size]);
    ip.answers
        .iter()
        .for_each(|answer| println!("{}", ip_to_string(&answer.data)));

    Ok(())
}
