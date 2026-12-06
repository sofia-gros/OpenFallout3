//! Group g1d: action-list parser dispatch, token classifier.

// ---- 00bf11d0: walk an action list and dispatch by trait ----
#[derive(Clone, PartialEq, Debug)]
pub struct ActEntry {
    pub trait_id: i32,
    pub fvalue: f32,
    pub m10: i32,
    pub text: String,
    pub text_len_marker: u32, // 0xffff means "compute strlen" in canon
    pub target_flags: u32,
    pub target_type: i32,
    pub child_traits: Vec<i32>,
    pub next_target: Option<Box<ActEntry>>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ActEvent {
    SetCurrent,
    ToggleFlag10000,
    UpdateChildren(Vec<i32>),
    AdvanceCurrent,
    SetFloat(i32, f32),
    SetStringViaTrait(i32),
    SetStringSpecial(i32),
    SetString(i32),
    Error(u8),
    SetFloatById(i32, i32, f32),
    SetRefById(i32, i32, i32),
}

pub fn run_action_list(entries: &[ActEntry], events: &mut Vec<ActEvent>) {
    let mut current: Option<&ActEntry> = None;
    let mut first_set = false;
    let mut aa: i32 = 0;
    for entry in entries {
        match entry.trait_id {
            6 => {
                current = Some(entry);
                if !first_set {
                    first_set = true;
                }
                events.push(ActEvent::SetCurrent);
            }
            7 => {
                if let Some(cur) = current {
                    if cur.target_flags & 0x10000 != 0 {
                        events.push(ActEvent::ToggleFlag10000);
                    }
                    let updated: Vec<i32> = cur
                        .child_traits
                        .iter()
                        .cloned()
                        .filter(|t| *t != 4004)
                        .collect();
                    events.push(ActEvent::UpdateChildren(updated));
                    current = cur.next_target.as_deref();
                    events.push(ActEvent::AdvanceCurrent);
                }
            }
            8 => {
                if let Some(_cur) = current {
                    let str_len = if entry.text_len_marker == 0xffff {
                        entry.text.len()
                    } else {
                        entry.text_len_marker as usize
                    };
                    let sentinel_case = entry.fvalue == -2147483648.0f32 && str_len != 0;
                    if !(sentinel_case || entry.m10 == 0xfc4 || entry.m10 == 0xfcc) {
                        events.push(ActEvent::SetFloat(entry.m10, entry.fvalue));
                    } else if entry.m10 == 0xbba {
                        events.push(ActEvent::SetStringViaTrait(entry.m10));
                    } else if entry.m10 == 0xfcc && entry.target_type == 0x386 {
                        events.push(ActEvent::SetStringSpecial(entry.m10));
                    } else {
                        events.push(ActEvent::SetString(entry.m10));
                    }
                } else {
                    events.push(ActEvent::Error(8));
                }
            }
            4 => aa = entry.fvalue as i32,
            5 => aa = 0,
            9 => {
                if aa != 0 {
                    events.push(ActEvent::SetFloatById(aa, entry.m10, entry.fvalue));
                } else {
                    events.push(ActEvent::Error(9));
                }
            }
            0xA => {
                if aa != 0 {
                    events.push(ActEvent::SetRefById(aa, entry.m10, entry.fvalue as i32));
                } else {
                    events.push(ActEvent::Error(0xA));
                }
            }
            2 => {
                if aa != 0 {
                    events.push(ActEvent::SetFloatById(aa, 2024, (entry.fvalue as i32) as f32));
                } else {
                    events.push(ActEvent::Error(2));
                }
            }
            3 => {
                if aa != 0 {
                    events.push(ActEvent::SetFloatById(aa, 2025, (entry.fvalue as i32) as f32));
                } else {
                    events.push(ActEvent::Error(3));
                }
            }
            _ => {}
        }
    }
}

// ---- 00beece0: classify a parsed token against the token-list tail ----
pub const VALUE_SENTINEL: f32 = -2147483648.0f32;

#[derive(Clone, PartialEq, Debug)]
pub struct Token {
    pub kind: i32,
    pub value: f32,
    pub integer: i32,
    pub text: String,
}

#[derive(Clone, PartialEq, Debug)]
pub enum TokEvent {
    Create,
    SetTemplateFromText,
    SetTemplateFallback,
    ClearTemplate,
    DeleteTail,
    DeleteCreated,
    AppendCreated,
}

pub struct ClassifyInput {
    pub parsed_value: f32,       // seam: text->float parse (used when !literal)
    pub lookup_value: f32,       // seam: trait-name lookup (used on '_' / '&_' prefix)
    pub scanned_float: f32,      // seam: sscanf %f result
    pub template_exists: bool,
    pub template_from_text: bool,
    pub tail: Vec<Token>, // last up to 3 tokens, oldest first
}

/// Canon threshold constants are unidentified globals; they arrive as seam inputs.
pub struct ClassifyConsts {
    pub template_value: f32, // value compared for template branches
    pub range_lo: f32,
    pub range_hi: f32, // NOTE canon: lo >= hi spellings preserved via inputs
    pub pair_lo: f32,
    pub pair_hi_a: f32,
    pub pair_hi_b: f32,
}

pub fn classify_token(
    trait_id: i32,
    text: &str,
    literal: bool,
    input: &ClassifyInput,
    consts: &ClassifyConsts,
    events: &mut Vec<TokEvent>,
) -> Token {
    let mut value = VALUE_SENTINEL;
    if !literal {
        value = input.parsed_value;
    }
    let bytes = text.as_bytes();
    if value == VALUE_SENTINEL
        && (bytes.first() == Some(&b'_')
            || (bytes.first() == Some(&b'&') && bytes.get(1) == Some(&b'_')))
    {
        value = input.lookup_value;
    }
    let mut token = Token { kind: 0, value, integer: value as i32, text: text.to_string() };
    events.push(TokEvent::Create);
    let is_numeric = text
        .chars()
        .all(|c| c.is_ascii_digit() || c == '-' || c == '.');
    if is_numeric {
        if value == VALUE_SENTINEL {
            value = input.scanned_float;
        }
        if value == 0.0 {
            value = input.scanned_float;
        }
        token.text = String::new();
        token.value = value;
        token.integer = value as i32;
    }
    let last = input.tail.last().cloned();
    let previous = if input.tail.len() >= 2 {
        Some(input.tail[input.tail.len() - 2].clone())
    } else {
        None
    };
    let third = if input.tail.len() >= 3 {
        Some(input.tail[input.tail.len() - 3].clone())
    } else {
        None
    };
    // Canon re-reads the tail position three times, yielding last/previous/third
    // as successive GetPrevious results; modelled here as tail slots.
    if trait_id == 3002
        && last.as_ref().map(|t| t.kind == 0 && t.value == consts.template_value).unwrap_or(false)
    {
        if !input.template_exists {
            events.push(TokEvent::SetTemplateFromText);
            if !input.template_from_text {
                events.push(TokEvent::SetTemplateFallback);
            }
        }
        events.push(TokEvent::DeleteTail);
        events.push(TokEvent::DeleteCreated);
    } else if trait_id == 1 && value == consts.template_value && input.template_exists {
        events.push(TokEvent::ClearTemplate);
        events.push(TokEvent::DeleteCreated);
    } else if trait_id == 3002
        && last.as_ref().map(|t| t.kind == 0 && t.value >= consts.range_lo && t.value <= consts.range_hi).unwrap_or(false)
    {
        events.push(TokEvent::DeleteCreated); // canon mutates last token kind/text (seam-visible)
    } else if trait_id == 3002 {
        token.kind = 8;
        token.integer = 3002;
        events.push(TokEvent::AppendCreated);
    } else if trait_id == 1
        && last.as_ref().map(|t| t.kind == 3001).unwrap_or(false)
        && previous.as_ref().map(|t| (t.kind == 4 || t.kind == 2) && t.value == value).unwrap_or(false)
    {
        events.push(TokEvent::DeleteTail);
        events.push(TokEvent::DeleteCreated);
    } else if trait_id == 1
        && last.as_ref().map(|t| t.kind == 3004).unwrap_or(false)
        && previous.as_ref().map(|t| t.kind == 3003).unwrap_or(false)
        && third.as_ref().map(|t| t.kind == 2 && t.value == value).unwrap_or(false)
    {
        events.push(TokEvent::DeleteTail);
        events.push(TokEvent::DeleteTail);
        events.push(TokEvent::DeleteCreated);
    } else {
        if (token.integer >= 4001 && token.integer <= 4125) || token.integer >= 10000 {
            if token.kind == 0 {
                token.kind = 4;
            } else if token.kind == 1 {
                token.kind = 5;
            }
        } else if token.integer >= 2000 && token.integer <= 2025 {
            if token.kind == 0 {
                token.kind = 2;
            } else if token.kind == 1 && last.is_some() {
                token.kind = 3;
            }
        } else if token.kind == 1 && token.value >= consts.range_lo && token.value <= consts.range_hi {
            token.kind = 7;
        }
        events.push(TokEvent::AppendCreated);
    }
    token
}
