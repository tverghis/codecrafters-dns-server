pub mod common;
mod section;

pub use section::{header::*, question::*, *};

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
}
