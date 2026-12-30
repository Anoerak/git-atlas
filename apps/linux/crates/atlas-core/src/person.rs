// How a commit's author is shown: a short name, initials and a colour that stays the same for the same person.
// Ported from the extension's core/format/name.ts and the macOS avatar view.

/// "Mira Kovac" becomes "Mira K."; a single word stays as it is.
pub fn short_name(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().collect();
    match (parts.first(), parts.last()) {
        (Some(first), Some(last)) if parts.len() > 1 => {
            let initial: String = last.chars().next().into_iter().flat_map(char::to_uppercase).collect();
            format!("{first} {initial}.")
        }
        (Some(first), _) => (*first).to_string(),
        _ => String::new(),
    }
}

/// Two letters: the first of the first and of the last word, or the first two of a single word. "?" for no name.
pub fn initials(name: &str) -> String {
    let words: Vec<&str> =
        name.split(|c: char| c.is_whitespace() || c == '-' || c == '_').filter(|word| !word.is_empty()).collect();
    let letters: Vec<Option<char>> = match words.as_slice() {
        [] => Vec::new(),
        [only] => vec![only.chars().next(), only.chars().nth(1)],
        [first, .., last] => vec![first.chars().next(), last.chars().next()],
    };
    let text: String = letters.into_iter().flatten().flat_map(char::to_uppercase).collect();
    if text.is_empty() { "?".into() } else { text }
}

pub const AVATAR_COLORS: usize = 8;

/// Which of the eight avatar colours a person gets: from the hash of the address when there is one, else from the name.
pub fn avatar_color(key: &str, name: &str) -> usize {
    let seed = if key.is_empty() { name } else { key };
    seed.bytes().fold(0u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(u32::from(byte)) & 0x7fff_ffff) as usize
        % AVATAR_COLORS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_keep_the_first_name_and_the_initial_of_the_last() {
        assert_eq!(short_name("Mira Kovac"), "Mira K.");
        assert_eq!(short_name("  Ada   Lovelace "), "Ada L.");
        assert_eq!(short_name("Linus"), "Linus");
        assert_eq!(short_name("Jean de la Fontaine"), "Jean F.");
        assert_eq!(short_name("émile zola"), "émile Z.");
        assert_eq!(short_name(""), "");
    }

    #[test]
    fn initials_come_from_the_first_and_last_word_or_the_first_two_letters() {
        assert_eq!(initials("Mira Kovac"), "MK");
        assert_eq!(initials("Jean de la Fontaine"), "JF");
        assert_eq!(initials("linus"), "LI");
        assert_eq!(initials("x"), "X");
        assert_eq!(initials("ada-lovelace"), "AL");
        assert_eq!(initials(""), "?");
        assert_eq!(initials("  "), "?");
    }

    #[test]
    fn a_person_keeps_their_colour() {
        assert_eq!(avatar_color("abc", "Ada"), avatar_color("abc", "Someone else"));
        assert_eq!(avatar_color("", "Ada"), avatar_color("", "Ada"));
        assert!(avatar_color("", "Grace Hopper") < AVATAR_COLORS);
        // 97 * 31 + 98 = 3105, then * 31 + 99 = 96354; 96354 % 8 = 2
        assert_eq!(avatar_color("abc", ""), 2);
    }
}
