mod name;
mod rr;

pub use name::*;
pub use rr::*;

#[repr(u8)]
#[derive(Debug, Copy, Clone)]
pub enum Type {
    A = 1,
    NS = 2,
    MD = 3,
    MF = 4,
    CNAME = 5,
    SOA = 6,
    MB = 7,
    MG = 8,
    MR = 9,
    NULL = 10,
    WKS = 11,
    PTR = 12,
    HINFO = 13,
    MINFO = 14,
    MX = 15,
    TXT = 16,

    // These values are only valid when used as QTYPE in a Question Section.
    AXFR = 252,
    MAILB = 253,
    MAILA = 254,
    ALL = 255,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone)]
pub enum Class {
    IN = 1,
    CS = 2,
    CH = 3,
    HS = 4,

    // These values are only valid when used as QCLASS in a Question Section.
    ANY = 255,
}
