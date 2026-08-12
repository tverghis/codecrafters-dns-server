#[derive(Debug)]
pub struct Name(pub String);

impl Name {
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
    fn name_to_bytes() {
        let qname = Name("google.com".into());

        assert_eq!(
            [
                6, b'g', b'o', b'o', b'g', b'l', b'e', 3, b'c', b'o', b'm', b'\x00'
            ],
            qname.to_bytes().as_slice()
        )
    }
}
