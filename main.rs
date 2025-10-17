use std::net::UdpSocket;

/*                                    1  1  1  1  1  1
      0  1  2  3  4  5  6  7  8  9  0  1  2  3  4  5
    +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
    |                      ID                       |
    +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
    |QR|   Opcode  |AA|TC|RD|RA|   Z    |   RCODE   |
    +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
    |                    QDCOUNT                    |
    +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
    |                    ANCOUNT                    |
    +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
    |                    NSCOUNT                    |
    +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
    |                    ARCOUNT                    |
    +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
*/

/*
    bytes [0, 1, 129, 128, 0, 1, 0, 1, 0, 0, 0, 0, 6, 103, 111, 111, 103, 108, 101, 3, 99, 111, 109, 0, 0, 1, 0, 1, 192, 12, 0,
 1, 0, 1, 0, 0, 0, 236, 0, 4, 172, 217, 30, 78]


*/

fn main() {
    let id: u16 = 1u16;
    let flags: u16 = 0b0_0000_0010_000_0000u16;
    let counts = [0u8, 1u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    let name = [
        6u8, b'g', b'o', b'o', b'g', b'l', b'e', 3u8, b'c', b'o', b'm', 0u8,
    ];
    let qtype: u16 = 1u16; // A ipv4
    let qclass: u16 = 1u16; // IN - Internet

    let mut msg = vec![];
    msg.extend_from_slice(&id.to_be_bytes());
    msg.extend_from_slice(&flags.to_be_bytes());
    msg.extend_from_slice(&counts);
    msg.extend_from_slice(&name);
    msg.extend_from_slice(&qtype.to_be_bytes());
    msg.extend_from_slice(&qclass.to_be_bytes());

    let socket = UdpSocket::bind(("0.0.0.0", 0)).expect("erro ao conectar ao udp socket");
    socket
        .connect(("127.0.0.53", 53))
        .expect("erro ao conectar ao resolver");
    socket
        .send(&msg)
        .expect("erro ao enviar mensagem pelo socket udp");

    let mut buf = [0; 512];

    let r = match socket.recv(&mut buf) {
        Ok(b) => {
            println!("recebi {}, bytes {:?}", b, &buf[..b]);
            &buf[11..28]
        }
        Err(r) => {
            println!("error ocorreu {:?}", r);
            return;
        }
    };

    let s = unsafe { str::from_utf8_unchecked(r) }; //dont check if r is a utf8 slice valid.

    println!("mensagem decodada: {}", s);
}
