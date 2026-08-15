#[repr(u8)]
#[derive(Debug, Clone, Copy)]
pub enum QR {
    Query = 0,
    Response = 1,
}

impl TryFrom<u8> for QR {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(QR::Query),
            1 => Ok(QR::Response),
            _ => anyhow::bail!("could not construct QR from value {value}"),
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy)]
pub enum Opcode {
    StandardQuery = 0,
    InverseQuery = 1,
    ServerStatus = 2,
    Reserved = 3,
}

impl TryFrom<u8> for Opcode {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Opcode::StandardQuery),
            1 => Ok(Opcode::InverseQuery),
            2 => Ok(Opcode::ServerStatus),
            3..=15 => Ok(Opcode::Reserved),
            _ => anyhow::bail!("could not construct Opcode from value {value}"),
        }
    }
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

impl TryFrom<u8> for ResponseCode {
    type Error = anyhow::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ResponseCode::NoError),
            1 => Ok(ResponseCode::FormatError),
            2 => Ok(ResponseCode::ServerFailure),
            3 => Ok(ResponseCode::NameError),
            4 => Ok(ResponseCode::NotImplemented),
            5 => Ok(ResponseCode::Refused),
            _ => anyhow::bail!("could not construct ResponseCode from value {value}"),
        }
    }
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

    fn from_bytes([high, low]: [u8; 2]) -> anyhow::Result<Self> {
        let qr = QR::try_from((high >> 7) & 0x01)?;
        let opcode = Opcode::try_from((high >> 3) & 0x0f)?;
        let aa = (high & 0b0000_0100) != 0;
        let tc = (high & 0b0000_0010) != 0;
        let rd = (high & 0b0000_0001) != 0;

        let ra = (low & 0b10000000) != 0;
        let z = Z;
        let rcode = ResponseCode::try_from(low & 0x0f)?;

        Ok(Self {
            qr,
            opcode,
            aa,
            tc,
            rd,
            ra,
            z,
            rcode,
        })
    }
}

#[derive(Debug)]
pub struct HeaderSection {
    pub id: u16,
    pub flags: HeaderFlags,
}

impl HeaderSection {
    pub const REQUIRED_BYTES: usize = 2 * 6;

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

    pub fn from_bytes(bytes: [u8; 12]) -> anyhow::Result<Self> {
        let id_bytes = bytes[0..2].try_into()?;
        let flags_bytes = bytes[2..4].try_into()?;

        let id = u16::from_be_bytes(id_bytes);
        let flags = HeaderFlags::from_bytes(flags_bytes)?;

        Ok(Self { id, flags })
    }
}
