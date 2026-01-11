use crate::simple_random;
pub const TYPE_A: u16 = 1;
pub const CLASS_IN: u16 = 1;

const RECURSION_DESIRED: u16 = 1 << 8;

#[derive(Debug, Clone, Copy, Default)]
pub struct DnsHeader {
    id: u16,
    flags: u16,
    num_questions: u16,
    num_answers: u16,
    num_authorities: u16,
    num_additionals: u16,
}

impl DnsHeader {
    pub fn new(
        id: u16,
        flags: u16,
        num_questions: u16,
        num_answers: u16,
        num_authorities: u16,
        num_additionals: u16,
    ) -> Self {
        Self {
            id,
            flags,
            num_questions,
            num_answers,
            num_authorities,
            num_additionals,
        }
    }
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(std::mem::size_of::<Self>());
        bytes.extend_from_slice(&self.id.to_be_bytes());
        bytes.extend_from_slice(&self.flags.to_be_bytes());
        bytes.extend_from_slice(&self.num_questions.to_be_bytes());
        bytes.extend_from_slice(&self.num_answers.to_be_bytes());
        bytes.extend_from_slice(&self.num_authorities.to_be_bytes());
        bytes.extend_from_slice(&self.num_additionals.to_be_bytes());
        bytes
    }
}

#[derive(Debug, Clone)]
pub struct DnsQuestion {
    name: Vec<u8>,
    type_: u16,
    class: u16,
}

impl DnsQuestion {
    pub fn new(name: Vec<u8>, type_: u16, class: u16) -> Self {
        Self { name, type_, class }
    }

    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = self.name;
        bytes.extend_from_slice(&self.type_.to_be_bytes());
        bytes.extend_from_slice(&self.class.to_be_bytes());
        bytes
    }
}

/// Build a Dns query.
pub fn build_query(domain_name: &str, record_type: u16) -> Vec<u8> {
    let name = encode_domain_name(domain_name);
    let id = simple_random();
    let header = DnsHeader::new(id, RECURSION_DESIRED, 1, 0, 0, 0);
    let question = DnsQuestion::new(name, record_type, CLASS_IN);

    [header.to_bytes(), question.to_bytes()].concat()
}

fn encode_domain_name(domain_name: &str) -> Vec<u8> {
    let mut encoded: Vec<u8> = domain_name
        .to_ascii_lowercase()
        .split('.')
        .map(encode_str)
        .flat_map(|encoded| encoded.into_iter())
        .collect();
    encoded.extend(0u8.to_be_bytes());

    encoded
}

/// Encode str into Vec<u8>, format as [str.len(), str.as_bytes()]
fn encode_str(s: &str) -> Vec<u8> {
    let mut bytes = vec![s.len() as u8];
    bytes.extend(s.as_bytes());
    bytes
}

#[cfg(test)]
mod tests {
    use crate::model::{DnsHeader, TYPE_A, build_query, encode_domain_name};

    #[test]
    fn test_to_bytes() {
        let dns_header = DnsHeader::new(1314, 1, 1, 0, 0, 0);
        assert_eq!(
            dns_header.to_bytes(),
            vec![5, 34, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn test_encode_domain_name() {
        let domain_name = "google.com";
        assert_eq!(
            encode_domain_name(domain_name),
            vec![6, 103, 111, 111, 103, 108, 101, 3, 99, 111, 109, 0]
        );
    }

    #[test]
    fn test_build_query() {
        let query = build_query("example.com", TYPE_A);
        println!("{:?}", query);
    }
}
