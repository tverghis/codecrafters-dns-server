mod section;

pub use section::header::*;
pub use section::question::*;

#[derive(Debug)]
pub struct Message {
    header: HeaderSection,
    question: QuestionSection,
}

impl Message {
    pub fn new_with_parts(header: HeaderSection, question: QuestionSection) -> Self {
        Self { header, question }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut output = Vec::new();

        output.extend(&self.header.to_bytes());
        output.extend(&self.question.to_bytes());

        output
    }
}
