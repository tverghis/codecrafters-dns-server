pub mod common;
mod section;

use std::{net::Ipv4Addr, time::Duration};

pub use section::{header::*, question::*, *};
use thiserror::Error;

use crate::dns::common::{Class, Name, RData, ResourceRecord, ResourceRecordSet, Type};

#[derive(Debug)]
pub struct Message {
    header: HeaderSection,
    question: QuestionSection,
    answer: AnswerSection,
}

impl Message {
    pub fn new_with_parts(
        header: HeaderSection,
        question: QuestionSection,
        answer: AnswerSection,
    ) -> Self {
        Self {
            header,
            question,
            answer,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut output = Vec::new();

        let qdcount = self.question.count();
        let ancount = self.answer.count();
        let nscount = 0;
        let arcount = 0;
        output.extend(&self.header.to_bytes(qdcount, ancount, nscount, arcount));
        output.extend(&self.question.to_bytes());
        output.extend(&self.answer.to_bytes());

        output
    }

    pub fn respond_to_bytes(bytes: &[u8]) -> Result<Self, PacketParseError> {
        let header_bytes = bytes[0..HeaderSection::REQUIRED_BYTES]
            .try_into()
            .map_err(|_| PacketParseError::Header)?;

        let incoming_header = HeaderSection::from_bytes(header_bytes)?;
        let rcode = match incoming_header.flags.opcode {
            Opcode::StandardQuery => ResponseCode::NoError,
            _ => ResponseCode::NotImplemented,
        };

        let header = HeaderSection {
            id: incoming_header.id,
            flags: HeaderFlags {
                qr: QR::Response,
                opcode: incoming_header.flags.opcode,
                aa: false,
                tc: false,
                rd: incoming_header.flags.rd,
                ra: false,
                z: Z,
                rcode,
            },
        };

        dbg!(&header);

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

        Ok(Self {
            header,
            question,
            answer,
        })
    }
}

#[derive(Debug, Error)]
pub enum PacketParseError {
    #[error("failed to parse header section")]
    Header,
    #[error("failed to parse question section")]
    Question,
    #[error("failed to parse answer section")]
    Answer,
}
