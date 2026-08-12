use std::{net::Ipv4Addr, time::Duration};

use crate::dns::common::{Class, Name, Type};

#[derive(Debug)]
pub enum RData {
    A(Ipv4Addr),
}

impl RData {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            RData::A(addr) => addr.octets().into(),
        }
    }
}

#[derive(Debug)]
pub struct ResourceRecord {
    pub name: Name,
    pub typ: Type,
    pub class: Class,
    pub ttl: Duration,
    pub data: RData,
}

impl ResourceRecord {
    fn to_bytes(&self) -> Vec<u8> {
        let mut output = Vec::new();

        output.extend_from_slice(&self.name.to_bytes());
        output.extend_from_slice(&(self.typ as u16).to_be_bytes());
        output.extend_from_slice(&(self.class as u16).to_be_bytes());

        let ttl_secs = self.ttl.as_secs() as u32;
        output.extend_from_slice(&ttl_secs.to_be_bytes());

        let data_bytes = self.data.to_bytes();
        output.extend_from_slice(&(data_bytes.len() as u16).to_be_bytes());
        output.extend_from_slice(&data_bytes);

        output
    }
}

#[derive(Debug)]
pub struct ResourceRecordSet {
    records: Vec<ResourceRecord>,
}

impl ResourceRecordSet {
    pub fn new(records: Vec<ResourceRecord>) -> Self {
        Self { records }
    }

    pub fn count(&self) -> u16 {
        self.records.len() as u16
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.records
            .iter()
            .flat_map(ResourceRecord::to_bytes)
            .collect()
    }
}
