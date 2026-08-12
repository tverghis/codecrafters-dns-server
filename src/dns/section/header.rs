#[repr(u8)]
#[derive(Debug, Clone, Copy)]
pub enum QR {
    Query = 0,
    Response = 1,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy)]
pub enum Opcode {
    StandardQuery = 0,
    InverseQuery = 1,
    ServerStatus = 2,
}

#[derive(Debug)]
pub struct Z;

#[repr(u8)]
#[derive(Debug, Clone, Copy)]
pub enum ResponseCode {
    NoError = 0,
    FormatError = 1,
    ServerFailure = 2,
    NameError = 3,
    NotImplemented = 4,
    Refused = 5,
}

#[derive(Debug)]
pub struct HeaderFlags {
    pub qr: QR,
    pub opcode: Opcode,
    pub aa: bool,
    pub tc: bool,
    pub rd: bool,
    pub ra: bool,
    pub z: Z,
    pub rcode: ResponseCode,
}

impl HeaderFlags {
    fn as_u16(&self) -> u16 {
        (self.qr as u16) << 15
            | (self.opcode as u16) << 11
            | (self.aa as u16) << 10
            | (self.tc as u16) << 9
            | (self.rd as u16) << 8
            | (self.ra as u16) << 7
            | 0 << 4
            | self.rcode as u16
    }
}

#[derive(Debug)]
pub struct HeaderSection {
    pub id: u16,
    pub flags: HeaderFlags,
}

impl HeaderSection {
    pub fn to_bytes(&self, qdcount: u16, ancount: u16, nscount: u16, arcount: u16) -> [u8; 12] {
        let flags = self.flags.as_u16();

        let mut output = [0; 12];

        output[0..2].copy_from_slice(&self.id.to_be_bytes());
        output[2..4].copy_from_slice(&flags.to_be_bytes());
        output[4..6].copy_from_slice(&qdcount.to_be_bytes());
        output[6..8].copy_from_slice(&ancount.to_be_bytes());
        output[8..10].copy_from_slice(&nscount.to_be_bytes());
        output[10..12].copy_from_slice(&arcount.to_be_bytes());

        output
    }
}
