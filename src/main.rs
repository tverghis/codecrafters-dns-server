use std::{
    net::{Ipv4Addr, UdpSocket},
    time::Duration,
};

use codecrafters_dns_server::dns::{common::*, *};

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
        qname: Name("codecrafters.io".into()),
        qtype: Type::A,
        qclass: Class::IN,
    }];
    let question = QuestionSection::with_entries(entries);

    let answer = ResourceRecordSet::new(vec![ResourceRecord {
        name: Name("codecrafters.io".into()),
        typ: Type::A,
        class: Class::IN,
        ttl: Duration::from_secs(60),
        data: RData::A(Ipv4Addr::new(8, 8, 8, 8)),
    }]);

    let resp = Message::new_with_parts(header, question, answer);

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
