#[derive(Debug)]
pub struct QName(pub String);

impl QName {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut label_bytes: Vec<_> = self
            .0
            .split('.')
            .map(Label::for_part)
            .flat_map(|label| label.to_bytes())
            .collect();

        label_bytes.push(b'\x00');

        label_bytes
    }
}

struct Label<'a> {
    part: &'a str,
}

impl<'a> Label<'a> {
    fn for_part(part: &'a str) -> Self {
        Self { part }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let total_len = 1 + self.part.len();

        let mut output = vec![0; total_len];

        output[0] = self.part.len() as u8;
        output[1..total_len].copy_from_slice(self.part.as_bytes());

        output
    }
}

#[repr(u8)]
#[derive(Debug, Copy, Clone)]
pub enum QType {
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
    AXFR = 252,
    MAILB = 253,
    MAILA = 254,
    ALL = 255,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone)]
pub enum QClass {
    IN = 1,
    CS = 2,
    CH = 3,
    HS = 4,
    ANY = 255,
}

#[derive(Debug)]
pub struct QuestionSectionEntry {
    pub qname: QName,
    pub qtype: QType,
    pub qclass: QClass,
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

    #[test]
    fn label_to_bytes() {
        let label = Label::for_part("google");
        assert_eq!(
            [6, b'g', b'o', b'o', b'g', b'l', b'e'],
            label.to_bytes().as_slice()
        );
    }

    #[test]
    fn qname_to_bytes() {
        let qname = QName("google.com".into());

        assert_eq!(
            [
                6, b'g', b'o', b'o', b'g', b'l', b'e', 3, b'c', b'o', b'm', b'\x00'
            ],
            qname.to_bytes().as_slice()
        )
    }

    #[test]
    fn question_section_to_bytes() {
        let qname = QName("google.com".into());
        let entry = QuestionSectionEntry {
            qname,
            qtype: QType::A,
            qclass: QClass::IN,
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
