use std::net::UdpSocket;

use codecrafters_dns_server::dns::*;

fn main() {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    let header = HeaderSection {
        id: 1234,
        flags: HeaderFlags {
            qr: QR::Response,
            opcode: Opcode::StandardQuery,
            aa: false,
            tc: false,
            rd: false,
            ra: false,
            z: Z,
            rcode: ResponseCode::NoError,
        },
        qdcount: 1,
        ancount: 0,
        nscount: 0,
        arcount: 0,
    };

    let entries = vec![QuestionSectionEntry {
        qname: QName("codecrafters.io".into()),
        qtype: QType::A,
        qclass: QClass::IN,
    }];
    let question = QuestionSection::with_entries(entries);

    let resp = Message::new_with_parts(header, question);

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
