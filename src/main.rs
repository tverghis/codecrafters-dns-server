use std::net::UdpSocket;

use codecrafters_dns_server::dns::*;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    let header = Header {
        id: 1234,
        flags: Flags {
            qr: QR::Response,
            opcode: Opcode::StandardQuery,
            aa: false,
            tc: false,
            rd: false,
            ra: false,
            z: Z,
            rcode: ResponseCode::NoError,
        },
        qdcount: 0,
        ancount: 0,
        nscount: 0,
        arcount: 0,
    };

    let resp = Message::new_with_parts(header);

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);
                udp_socket
                    .send_to(&resp.to_bytes(), source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
