use crate::dns::common::{Class, Name, Type};

#[derive(Debug)]
pub struct QuestionSectionEntry {
    pub qname: Name,
    pub qtype: Type,
    pub qclass: Class,
}

impl QuestionSectionEntry {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut output = Vec::new();

        output.extend(self.qname.to_bytes());
        output.extend((self.qtype as u16).to_be_bytes());
        output.extend((self.qclass as u16).to_be_bytes());

        output
    }
}

#[derive(Debug)]
pub struct QuestionSection {
    entries: Vec<QuestionSectionEntry>,
}

impl QuestionSection {
    pub fn with_entries(entries: Vec<QuestionSectionEntry>) -> Self {
        Self { entries }
    }

    pub fn count(&self) -> u16 {
        self.entries.len() as u16
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.entries
            .iter()
            .flat_map(|entry| entry.to_bytes())
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::dns::common::*;

    #[test]
    fn question_section_to_bytes() {
        let qname = Name("google.com".into());
        let entry = QuestionSectionEntry {
            qname,
            qtype: Type::A,
            qclass: Class::IN,
        };
        let question_section = QuestionSection::with_entries(vec![entry]);

        assert_eq!(
            [
                6, b'g', b'o', b'o', b'g', b'l', b'e', 3, b'c', b'o', b'm', b'\x00', b'\x00',
                b'\x01', b'\x00', b'\x01'
            ],
            question_section.to_bytes().as_slice()
        )
    }
}
