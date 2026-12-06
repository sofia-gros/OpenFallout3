// Script compiler helpers: reference resolution (0051a3a0) and the
// expression-line word tokenizer (0051a890).

/// VA 0051a3a0: resolve a token name to a reference entry.
#[derive(Clone)]
pub struct RefVarEntry {
    pub name: String,
    pub form: u32,
    pub variable_id: u32,
}
pub struct Token51a3a0 {
    pub name: String,
    pub ref_index: u32,
    pub form: u32,
    pub variable_id: u32,
}
pub struct RefResolveSeams<'a> {
    pub name_eq: &'a dyn Fn(&str, &str) -> bool, // case-insensitive compare seam
    pub name_eq_player: &'a dyn Fn(&str) -> bool,
    pub lookup_by_name: &'a dyn Fn(&str) -> u32, // 0x004551c0
    pub form_type: &'a dyn Fn(u32) -> u32,
    pub lookup_by_id: &'a dyn Fn(u32) -> u32, // 0x00455190
    pub is_refr: &'a dyn Fn(u32) -> bool,
    pub is_persistent: &'a dyn Fn(u32) -> bool,
    pub player_token: u32,
    pub runtime_mode: u32,
}
/// strtoul base-16 seam equivalent: returns (value, fully consumed).
fn parse_hex(s: &str) -> (u32, bool) {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i + 1 < bytes.len() && bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
        i += 2;
    }
    let start = i;
    let mut value: u32 = 0;
    while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
        value = value.wrapping_mul(16).wrapping_add((bytes[i] as char).to_digit(16).unwrap());
        i += 1;
    }
    if i == start {
        return (0, false);
    }
    (value, i == bytes.len())
}
pub fn resolve_0051a3a0(
    ref_vars: &mut Vec<RefVarEntry>,
    ref_count: &mut u32,
    token: &mut Token51a3a0,
    variable: bool,
    allow_unknown: bool,
    seams: &RefResolveSeams,
    errors: &mut Vec<String>,
) -> bool {
    let mut result = false;
    let mut index: u32 = 1;
    for entry in ref_vars.iter_mut() {
        if (seams.name_eq)(&entry.name, &token.name) {
            token.ref_index = index;
            token.form = entry.form;
            if variable {
                entry.variable_id = token.variable_id;
            } else {
                token.variable_id = entry.variable_id;
            }
            result = true;
            break;
        }
        index += 1;
    }
    if !result {
        let mut reference = RefVarEntry {
            name: String::new(),
            form: 0,
            variable_id: 0,
        };
        if variable {
            result = true;
        } else {
            if (seams.name_eq_player)(&token.name) {
                reference.form = seams.player_token;
                result = true;
            }
            if !result {
                reference.form = (seams.lookup_by_name)(&token.name);
                if reference.form != 0 {
                    if (seams.form_type)(reference.form) == 3 {
                        reference.form = 0;
                    } else {
                        result = true;
                    }
                }
            }
            if !result {
                let (form_id, consumed) = parse_hex(&token.name);
                if form_id != 0 && consumed {
                    reference.form = (seams.lookup_by_id)(form_id);
                    if reference.form != 0 {
                        result = true;
                    }
                }
            }
            if result && seams.runtime_mode != 1 {
                if (seams.is_refr)(reference.form) && !(seams.is_persistent)(reference.form) {
                    errors.push(format!(
                        "Non-persistent reference '{}' cannot be used in a script.",
                        token.name
                    ));
                    result = false;
                }
            }
        }
        if result || allow_unknown {
            result = true;
            if variable {
                reference.form = 0;
                reference.variable_id = token.variable_id;
            } else {
                token.form = reference.form;
                reference.variable_id = 0;
            }
            reference.name = token.name.clone();
            *ref_count += 1;
            ref_vars.push(reference);
            token.ref_index = *ref_count;
        }
    }
    result
}

/// VA 0051a890: read one word from an expression line. Error message
/// texts are seam strings (canon DAT string constants).
pub struct Word518890 {
    pub text: String,
    pub reference: u32,
    pub type_byte: u8,
}
pub struct TokenizeMsgs {
    pub unbalanced_quotes: String,
    pub ref_not_allowed: String,
    pub already_ref: String,
    pub unknown_ref: String,
    pub not_a_ref: String,
    pub bad_form_kind: String,
    pub type_x: String,
}
pub trait TokenizeSeams {
    fn skip_spaces(&mut self, line: &[u8], offset: &mut usize); // 0x00519c90
    fn has_balanced_quotes(&self, line: &[u8], offset: usize) -> bool;
    fn error(&mut self, msg: &str, word: Option<&str>); // 0x00519ec0
    fn resolve_ref(&mut self, word: &mut Word518890, flag5: bool) -> bool; // 0x0051a3a0(word, 0, flag5)
    fn check_ref(&mut self, word: &Word518890) -> bool; // 0x0051a6b0
    fn parse_ref(&mut self, word: &mut Word518890) -> bool; // 0x00519b30
    fn entry_form(&self, ref_id: u32) -> u32; // 0x00519cc0 -> pForm
    fn cast_b(&self, form: u32) -> bool;
    fn cast_a(&self, form: u32) -> bool;
    fn form_name(&self, form: u32) -> String;
}
fn ch(line: &[u8], i: usize) -> u8 {
    line.get(i).copied().unwrap_or(0)
}
pub fn tokenize_0051a890(
    seams: &mut dyn TokenizeSeams,
    msgs: &TokenizeMsgs,
    word: &mut Word518890,
    line: &[u8],
    offset: &mut usize,
    allow_ref: bool,
    flag5: bool,
) -> i32 {
    seams.skip_spaces(line, offset);
    let mut len: i32 = 0;
    if ch(line, *offset) == b'"' {
        if !seams.has_balanced_quotes(line, *offset) {
            seams.error(&msgs.unbalanced_quotes, None);
            return 0;
        }
        // Canon overwrites the opening quote with a space, then finds the
        // next quote as the end; the word is the text between them.
        let start = *offset;
        let mut end = start + 1;
        while ch(line, end) != b'"' && end <= line.len() {
            end += 1;
        }
        word.text = String::from_utf8_lossy(&line[start + 1..end.min(line.len())]).into_owned();
        len = word.text.len() as i32;
        *offset = (len as usize) + *offset + 2;
        if ch(line, *offset) == b'.' {
            if !allow_ref {
                seams.error(&msgs.ref_not_allowed, None);
                return 0;
            }
            if word.reference > 0 {
                seams.error(&msgs.already_ref, None);
                return 0;
            }
            *offset += 1;
            if !seams.resolve_ref(word, flag5) {
                let t = word.text.clone();
                seams.error(&msgs.unknown_ref, Some(&t));
                return 0;
            }
            return tokenize_0051a890(seams, msgs, word, line, offset, true, flag5);
        }
    }
    if len == 0 {
        loop {
            let c = ch(line, *offset);
            if !(c.is_ascii_alphanumeric() || c == b'.' || c == b'-' || c == b'_') {
                break;
            }
            word.text.push(c as char);
            len += 1;
            *offset += 1;
            if c == b'.' {
                if word.text.as_bytes()[0].is_ascii_alphabetic() {
                    if !allow_ref {
                        seams.error(&msgs.ref_not_allowed, None);
                        return 0;
                    }
                    if word.reference != 0 {
                        seams.error(&msgs.already_ref, None);
                        return 0;
                    }
                    word.text.pop();
                    if !seams.resolve_ref(word, flag5) {
                        let t = word.text.clone();
                        seams.error(&msgs.unknown_ref, Some(&t));
                        return 0;
                    }
                    return tokenize_0051a890(seams, msgs, word, line, offset, true, flag5);
                }
            }
        }
    }
    if allow_ref {
        if word.reference > 0 {
            if !seams.check_ref(word) && !seams.parse_ref(word) {
                let t = word.text.clone();
                seams.error(&msgs.not_a_ref, Some(&t));
                return 0;
            }
            let form = seams.entry_form(word.reference);
            let cast_b = seams.cast_b(form);
            let cast_a = seams.cast_a(form);
            if !cast_b && !cast_a && !flag5 {
                let n = seams.form_name(form);
                seams.error(&msgs.bad_form_kind, Some(&n));
                return 0;
            }
            if cast_a && word.type_byte == b'X' {
                seams.error(&msgs.type_x, None);
                return 0;
            }
        }
        if word.type_byte == 0 && !seams.check_ref(word) {
            seams.parse_ref(word);
        }
    }
    len
}
