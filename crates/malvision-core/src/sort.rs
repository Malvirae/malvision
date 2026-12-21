use std::cmp::Ordering;

/// Fold common French/Latin accented lowercase chars to their base ASCII letter.
fn fold_diacritic(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'æ' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'œ' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        other => other,
    }
}

enum Token<'a> {
    Symbol(char),
    Number(&'a str),
    Letter(char),
}

impl Token<'_> {
    const fn bucket(&self) -> u8 {
        match self {
            Self::Symbol(_) => 0,
            Self::Number(_) => 1,
            Self::Letter(_) => 2,
        }
    }
}

struct TokenIter<'a> {
    rest: &'a str,
}

impl<'a> Iterator for TokenIter<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let first = self.rest.chars().next()?;
        if first.is_ascii_digit() {
            let end = self
                .rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(self.rest.len());
            let digits = &self.rest[..end];
            self.rest = &self.rest[end..];
            Some(Token::Number(digits))
        } else {
            self.rest = &self.rest[first.len_utf8()..];
            if first.is_alphanumeric() {
                let lowered = first.to_lowercase().next().unwrap_or(first);
                Some(Token::Letter(fold_diacritic(lowered)))
            } else {
                Some(Token::Symbol(first))
            }
        }
    }
}

fn compare_digit_runs(a: &str, b: &str) -> Ordering {
    let trimmed_a = a.trim_start_matches('0');
    let trimmed_b = b.trim_start_matches('0');
    trimmed_a
        .len()
        .cmp(&trimmed_b.len())
        .then_with(|| trimmed_a.cmp(trimmed_b))
        .then_with(|| a.len().cmp(&b.len()))
}

/// Compares two display names using Windows/v1-style ordering:
/// symbols/punctuation (bucket 0, e.g. `!`, `#`, `-`, `_`) strictly before
/// natural digit runs (bucket 1, `2 < 10`) strictly before
/// case- and diacritic-insensitive letters (bucket 2), with deterministic tie-breaking.
#[must_use]
pub fn compare_display_names(a: &str, b: &str) -> Ordering {
    let mut it_a = TokenIter { rest: a };
    let mut it_b = TokenIter { rest: b };

    loop {
        match (it_a.next(), it_b.next()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ta), Some(tb)) => {
                let ord = ta.bucket().cmp(&tb.bucket());
                if ord != Ordering::Equal {
                    return ord;
                }
                let seg_ord = match (ta, tb) {
                    (Token::Symbol(ca), Token::Symbol(cb)) => ca.cmp(&cb),
                    (Token::Number(na), Token::Number(nb)) => compare_digit_runs(na, nb),
                    (Token::Letter(la), Token::Letter(lb)) => la.cmp(&lb),
                    _ => Ordering::Equal,
                };
                if seg_ord != Ordering::Equal {
                    return seg_ord;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compare_display_names;

    #[test]
    fn symbols_then_numbers_then_letters_with_natural_order() {
        let mut items = vec![
            "SRV-10",
            "Alpha",
            "01 - Infra",
            "_ZEBRA",
            "étoile",
            "SRV-2",
            "AA Client",
            "_ALOA INTRA",
            "Ecran",
            "!Urgent",
            "-Net",
            "#Core",
        ];
        items.sort_by(|a, b| compare_display_names(a, b));
        assert_eq!(
            items,
            vec![
                "!Urgent",
                "#Core",
                "-Net",
                "_ALOA INTRA",
                "_ZEBRA",
                "01 - Infra",
                "AA Client",
                "Alpha",
                "Ecran",
                "étoile",
                "SRV-2",
                "SRV-10",
            ]
        );
    }

    #[test]
    fn diacritic_and_case_insensitive_primary_order() {
        assert_eq!(
            compare_display_names("ecole", "Élan"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_display_names("Ecran", "étoile"),
            std::cmp::Ordering::Less
        );
    }
}
