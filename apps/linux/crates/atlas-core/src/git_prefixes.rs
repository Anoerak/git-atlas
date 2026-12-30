//! The prefixes git puts before a failure or a warning, as its catalogs translate them, so that `git_message` finds the line that
//! says what went wrong in output that is not English. Read from the catalogs in /usr/share/locale (git 2.56.1: 22 languages, 15 of
//! them translate at least one of these prefixes); a language without a catalog prints the English ones. A test compares this
//! table with the catalogs installed where it runs.

pub const REASONS: &[&str] = &[
    "fatal: ",
    "error: ",
    "fataal: ",
    "fout: ",
    "ФАТАЛНА ГРЕШКА: ",
    "ГРЕШКА: ",
    "Schwerwiegend: ",
    "Fehler: ",
    "fatal\u{a0}: ",
    "erreur\u{a0}: ",
    "marfach: ",
    "earráid: ",
    "kesalahan: ",
    "erro: ",
    "ödesdigert: ",
    "fel: ",
    "onulmaz: ",
    "hata: ",
    "збій: ",
    "помилка: ",
    "lỗi nghiêm trọng: ",
    "lỗi: ",
    "致命错误：",
    "错误：",
    "致命錯誤: ",
    "錯誤: ",
    "致命的 : ",
    "エラー : ",
];

pub const WARNINGS: &[&str] = &[
    "warning: ",
    "waarskuwing: ",
    "ПРЕДУПРЕЖДЕНИЕ: ",
    "avís: ",
    "Warnung: ",
    "advertencia: ",
    "avertissement\u{a0}: ",
    "rabhadh: ",
    "peringatan: ",
    "aviso: ",
    "varning: ",
    "uyarı: ",
    "попередження: ",
    "cảnh báo: ",
    "警告：",
    "警告: ",
    "警告 : ",
];

#[cfg(test)]
mod tests {
    use super::*;

    // Every installed git catalog: what it says for the three prefixes must be in the table, or a git that was updated with new
    // translations is no longer understood.
    #[test]
    fn the_table_covers_the_git_catalogs_installed_here() {
        let Ok(folders) = std::fs::read_dir("/usr/share/locale") else { return };
        if std::process::Command::new("msgunfmt").arg("--version").output().is_err() {
            eprintln!("skipped: msgunfmt is not installed");
            return;
        }
        let mut checked = 0;
        for folder in folders.flatten() {
            let catalog = folder.path().join("LC_MESSAGES/git.mo");
            if !catalog.is_file() {
                continue;
            }
            let out = std::process::Command::new("msgunfmt").arg(&catalog).output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            for (msgid, table) in [("fatal: ", REASONS), ("error: ", REASONS), ("warning: ", WARNINGS)] {
                let Some(at) = text.find(&format!("msgid \"{msgid}\"\nmsgstr \"")) else { continue };
                let rest = &text[at + format!("msgid \"{msgid}\"\nmsgstr \"").len()..];
                let translated = rest[..rest.find("\"\n").unwrap()].replace("\\xa0", "\u{a0}");
                if !translated.is_empty() {
                    assert!(table.contains(&translated.as_str()), "{}: {msgid:?} is {translated:?}", catalog.display());
                }
            }
            checked += 1;
        }
        eprintln!("compared {checked} catalogs");
    }
}
