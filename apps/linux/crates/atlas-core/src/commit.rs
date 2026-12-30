// Port of commit-record.swift.

pub const SHORT_HASH_LENGTH: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitRecord {
    pub hash: String,
    pub parents: Vec<String>,
    pub author_name: String,
    pub author_email: String,
    pub author_time: i64,
    pub subject: String,
}

pub fn short_hash(hash: &str) -> &str {
    hash.get(..SHORT_HASH_LENGTH).unwrap_or(hash)
}
