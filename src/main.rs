use std::net::UdpSocket;

use codecrafters_dns_server::dns::Message;

fn main() {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);
                let msg = Message::respond_to_bytes(&buf);

                match msg {
                    Ok(msg) => udp_socket
                        .send_to(&msg.to_bytes(), source)
                        .expect("Failed to send response"),
                    Err(e) => {
                        panic!("{e}");
                    }
                };
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
