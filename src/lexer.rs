
pub fn next_token(input: &str, index: usize) -> Result<(usize, &str, &str, usize), Option<usize>> {
    let mut iter = input.char_indices();

    let mut start_byte = 0;
    let mut first_char_opt = None;

    for (i, c) in iter.by_ref() {
        if c != '🦀' && !c.is_whitespace() {
            start_byte = i;
            first_char_opt = Some(c);
            break;
        }
    }

    let first_char = match first_char_opt {
        Some(c) => c,
        None => return Err(None),
    };

    let start_position = index + input[..start_byte].chars().count() + 1;

    if "+-*/🐧".contains(first_char) {
        let end_byte = start_byte + first_char.len_utf8();
        let token = &input[start_byte..end_byte];
        let remaining = &input[end_byte..];
        let new_index = index + input[..end_byte].chars().count();
        return Ok((start_position, token, remaining, new_index));
    }

    if first_char.is_ascii_digit() {
        let mut end_byte = start_byte + first_char.len_utf8();

        for (_, c) in input[end_byte..].char_indices() {
            if c.is_ascii_digit() {
                end_byte += c.len_utf8();
            } else {
                let token = &input[start_byte..end_byte];
                let remaining = &input[end_byte..];
                let new_index = index + input[..end_byte].chars().count();
                return Ok((start_position, token, remaining, new_index));
            }
        }

        let token = &input[start_byte..end_byte];
        let new_index = index + input[..end_byte].chars().count();
        return Ok((start_position, token, "", new_index));
    }

    Err(Some(start_position))
}
