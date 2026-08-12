use crate::dns::common::ResourceRecordSet;

pub mod header;
pub mod question;

pub type AnswerSection = ResourceRecordSet;
