// Port of avatar-key.swift. Gravatar looks pictures up by the SHA-256 of the trimmed, lower-cased address, so the address itself
// never leaves the machine.

use crate::sha256::sha256_hex;

pub fn avatar_key(email: &str) -> String {
    let normalised = email.trim().to_lowercase();
    if normalised.contains('@') { sha256_hex(normalised.as_bytes()) } else { String::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_ignores_case_and_surrounding_space_and_an_address_without_at_has_none() {
        assert_eq!(avatar_key("  Ada@Example.com\n"), avatar_key("ada@example.com"));
        assert_eq!(avatar_key("ada@example.com").len(), 64);
        assert_eq!(avatar_key("not an address"), "");
        assert_eq!(avatar_key(""), "");
    }
}
