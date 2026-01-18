use crate::{ByteBuffer, simple_random};
pub const TYPE_A: u16 = 1;
pub const CLASS_IN: u16 = 1;

const RECURSION_DESIRED: u16 = 1 << 8;
const COMPRESSION_FLAG: u8 = 0b11000000;
const COMPRESSION_LOWBITS: u8 = 0b00111111;

#[derive(Debug, Clone, PartialEq)]
pub struct DnsPacket {
    pub header: DnsHeader,
    pub questions: Vec<DnsQuestion>,
    pub answers: Vec<DnsRecord>,
    pub authorities: Vec<DnsRecord>,
    pub additionals: Vec<DnsRecord>,
}

impl DnsPacket {
    pub fn from_bytes(data: &[u8]) -> Self {
        let mut byte_buffer = ByteBuffer::new(data);
        let header = DnsHeader::from_bytes(&mut byte_buffer);
        let questions = (0..header.num_questions)
            .map(|_| DnsQuestion::from_bytes(&mut byte_buffer))
            .collect();
        let answers = (0..header.num_answers)
            .map(|_| DnsRecord::from_bytes(&mut byte_buffer))
            .collect();
        let authorities = (0..header.num_authorities)
            .map(|_| DnsRecord::from_bytes(&mut byte_buffer))
            .collect();
        let additionals = (0..header.num_additionals)
            .map(|_| DnsRecord::from_bytes(&mut byte_buffer))
            .collect();
        Self {
            header,
            questions,
            answers,
            authorities,
            additionals,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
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

    pub fn from_bytes(byte_buffer: &mut ByteBuffer) -> Self {
        let id = byte_buffer.read_u16();
        let flags = byte_buffer.read_u16();
        let num_questions = byte_buffer.read_u16();
        let num_answers = byte_buffer.read_u16();
        let num_authorities = byte_buffer.read_u16();
        let num_additionals = byte_buffer.read_u16();
        Self {
            id,
            flags,
            num_questions,
            num_answers,
            num_authorities,
            num_additionals,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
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

    pub fn from_bytes(byte_buffer: &mut ByteBuffer) -> Self {
        let mut name_bytes = vec![];
        while let len = byte_buffer.read_u8()
            && len != 0u8
        {
            name_bytes.extend_from_slice(byte_buffer.read(len as usize));
            name_bytes.push(b'.');
        }
        // remove last '.'
        if !name_bytes.is_empty() {
            name_bytes.pop();
        }
        let type_ = byte_buffer.read_u16();
        let class = byte_buffer.read_u16();
        Self {
            name: name_bytes,
            type_,
            class,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DnsRecord {
    pub name: Vec<u8>,
    pub type_: u16,
    pub class: u16,
    pub ttl: u32,
    pub data: Vec<u8>,
}

impl DnsRecord {
    pub fn from_bytes(byte_buffer: &mut ByteBuffer) -> Self {
        let name = decode_name(byte_buffer);
        let type_ = byte_buffer.read_u16();
        let class = byte_buffer.read_u16();
        let ttl = byte_buffer.read_u32();
        let data_len = byte_buffer.read_u16();
        let data = Vec::from(byte_buffer.read(data_len as usize));
        Self {
            name,
            type_,
            class,
            ttl,
            data,
        }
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

fn decode_name(byte_buffer: &mut ByteBuffer) -> Vec<u8> {
    let mut name_bytes = vec![];
    while let len = byte_buffer.read_u8()
        && len != 0u8
    {
        if (len & COMPRESSION_FLAG) == COMPRESSION_FLAG {
            name_bytes.extend(decode_compressed_name(len, byte_buffer));
            return name_bytes;
        } else {
            name_bytes.extend_from_slice(byte_buffer.read(len as usize));
            name_bytes.push(b'.');
        }
    }
    if !name_bytes.is_empty() {
        name_bytes.pop();
    }

    name_bytes
}

fn decode_compressed_name(len: u8, byte_buffer: &mut ByteBuffer) -> Vec<u8> {
    let pointer = [(len & COMPRESSION_LOWBITS), byte_buffer.read_u8()];
    let pointer = u16::from_be_bytes(pointer);
    let current_pos = byte_buffer.tell();
    byte_buffer.seek(pointer as usize);
    let result = decode_name(byte_buffer);
    byte_buffer.seek(current_pos);
    result
}

#[cfg(test)]
mod tests {
    const TEST_URL: &'static str = "www.example.com";
    use crate::{
        ByteBuffer, CLASS_IN, DnsPacket, DnsQuestion, DnsRecord,
        model::{DnsHeader, TYPE_A, build_query, encode_domain_name},
    };

    fn get_url_bytes(url: &str) -> Vec<u8> {
        Vec::from(url.as_bytes())
    }

    #[test]
    fn test_dns_header() {
        let dns_header = DnsHeader::new(1314, 1, 1, 0, 0, 0);
        let bytes = dns_header.to_bytes();
        assert_eq!(bytes, vec![5, 34, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0]);
        let mut byte_buffer = ByteBuffer::new(&bytes);

        let deserialized = DnsHeader::from_bytes(&mut byte_buffer);
        assert_eq!(dns_header, deserialized);
    }

    #[test]
    fn test_dns_question() {
        let domain_name = "google.com";
        let encoded = encode_domain_name(domain_name);
        let mut dns_question = DnsQuestion::new(encoded, TYPE_A, CLASS_IN);
        let serialized = dns_question.clone().to_bytes();

        let mut byte_buffer = ByteBuffer::new(&serialized);
        let deserialized = DnsQuestion::from_bytes(&mut byte_buffer);
        dns_question.name = Vec::from(domain_name.as_bytes());

        assert_eq!(dns_question, deserialized);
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
        let query = build_query(TEST_URL, TYPE_A);
        // skip random id's comparison
        assert_eq!(
            query[2..],
            vec![
                243, 58, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 3, 119, 119, 119, 7, 101, 120, 97, 109, 112,
                108, 101, 3, 99, 111, 109, 0, 0, 1, 0, 1
            ][2..]
        );
    }

    #[test]
    fn test_parsing_dns_record() {
        let response = vec![
            9, 148, 129, 128, 0, 1, 0, 2, 0, 0, 0, 0, 3, 119, 119, 119, 7, 101, 120, 97, 109, 112,
            108, 101, 3, 99, 111, 109, 0, 0, 1, 0, 1, 192, 12, 0, 1, 0, 1, 0, 0, 1, 44, 0, 4, 104,
            18, 27, 120, 192, 12, 0, 1, 0, 1, 0, 0, 1, 44, 0, 4, 104, 18, 26, 120,
        ];
        let mut byte_buffer = ByteBuffer::new(&response);
        let _dns_header = DnsHeader::from_bytes(&mut byte_buffer);
        let _dns_question = DnsQuestion::from_bytes(&mut byte_buffer);
        let dns_record = DnsRecord::from_bytes(&mut byte_buffer);
        assert_eq!(
            dns_record,
            DnsRecord {
                name: get_url_bytes(TEST_URL),
                type_: TYPE_A,
                class: CLASS_IN,
                ttl: 300,
                data: vec![104, 18, 27, 120]
            }
        );
    }

    #[test]
    fn test_parsing_dns_packet() {
        let response = vec![
            9, 148, 129, 128, 0, 1, 0, 2, 0, 0, 0, 0, 3, 119, 119, 119, 7, 101, 120, 97, 109, 112,
            108, 101, 3, 99, 111, 109, 0, 0, 1, 0, 1, 192, 12, 0, 1, 0, 1, 0, 0, 1, 44, 0, 4, 104,
            18, 27, 120, 192, 12, 0, 1, 0, 1, 0, 0, 1, 44, 0, 4, 104, 18, 26, 120,
        ];
        let dns_packet = DnsPacket::from_bytes(&response);
        assert_eq!(
            dns_packet,
            DnsPacket {
                header: DnsHeader {
                    id: 2452,
                    flags: 33152,
                    num_questions: 1,
                    num_answers: 2,
                    num_authorities: 0,
                    num_additionals: 0
                },
                questions: vec![DnsQuestion {
                    name: get_url_bytes(TEST_URL),
                    type_: TYPE_A,
                    class: CLASS_IN
                }],
                answers: vec![
                    DnsRecord {
                        name: get_url_bytes(TEST_URL),
                        type_: TYPE_A,
                        class: CLASS_IN,
                        ttl: 300,
                        data: vec![104, 18, 27, 120]
                    },
                    DnsRecord {
                        name: get_url_bytes(TEST_URL),
                        type_: TYPE_A,
                        class: CLASS_IN,
                        ttl: 300,
                        data: vec![104, 18, 26, 120]
                    }
                ],
                authorities: vec![],
                additionals: vec![]
            }
        );
    }
}
