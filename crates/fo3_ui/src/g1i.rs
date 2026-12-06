//! Group g1i: markup layout parse, texture atlas lookup.

// ---- 00bf14c0: atlas definition lookup (cache first, then file parse) ----
#[derive(Clone, PartialEq, Debug)]
pub struct AtlasEntry {
    pub definition: String,
    pub image: String,
    pub texture: String,
    pub rect: [f32; 4], // left, top, right, bottom (right/bottom already extended)
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct AtlasOut {
    pub texture: Option<String>,
    pub bounds: Option<[f32; 4]>, // canon order: [left, right, top, bottom] slots 0,1,2,3
    pub parsed_entries: Vec<AtlasEntry>,
}

fn bounds_of(e: &AtlasEntry) -> [f32; 4] {
    // canon writes bounds[0]=left, bounds[3]=bottom, bounds[2]=top, bounds[1]=right
    [e.rect[0], e.rect[2], e.rect[1], e.rect[3]]
}

pub fn atlas_lookup(
    definition: Option<&str>,
    image: Option<&str>,
    want_texture: bool,
    want_bounds: bool,
    cache: &[AtlasEntry],
    file_lines: Option<&[String]>,
) -> AtlasOut {
    let mut out = AtlasOut::default();
    let (definition, image) = match (definition, image) {
        (Some(d), Some(i)) => (d, i),
        _ => return out,
    };
    if !want_texture && !want_bounds {
        return out;
    }
    let image_base = image.rsplit('\\').next().unwrap_or(image);
    let mut found_image = false;
    let mut found_definition = false;
    for entry in cache {
        if entry.definition == definition {
            found_definition = true;
        }
        if entry.image == image_base {
            if want_texture {
                out.texture = Some(entry.texture.clone());
            }
            if want_bounds {
                out.bounds = Some(bounds_of(entry));
            }
            found_image = true;
        }
    }
    if found_image || (!found_image && found_definition) {
        return out;
    }
    if let Some(lines) = file_lines {
        let dir = match definition.rfind('\\') {
            Some(p) => &definition[..p + 1],
            None => "",
        };
        for line in lines {
            let first = line.chars().next().unwrap_or('\0');
            if matches!(first, '#' | '\n' | '\t' | '\r' | ' ') {
                continue;
            }
            let mut tokens = line.split(|c| c == ' ' || c == ',' || c == '\t');
            let image_tok = tokens.next().unwrap_or("").to_string();
            let texture_tok = tokens.next().unwrap_or("");
            let texture = format!("{}{}", dir, texture_tok);
            tokens.next();
            tokens.next();
            let next_f = |tokens: &mut dyn Iterator<Item = &str>| -> f32 {
                tokens.next().unwrap_or("").parse::<f32>().unwrap_or(0.0)
            };
            let left = next_f(&mut tokens);
            let top = next_f(&mut tokens);
            tokens.next(); // canon: one token with split set " ," only
            let mut right = next_f(&mut tokens);
            let mut bottom = next_f(&mut tokens);
            right += left;
            bottom += top;
            let entry = AtlasEntry {
                definition: definition.to_string(),
                image: image_tok,
                texture,
                rect: [left, top, right, bottom],
            };
            if entry.image == image_base {
                if want_texture {
                    out.texture = Some(entry.texture.clone());
                }
                if want_bounds {
                    out.bounds = Some(bounds_of(&entry));
                }
            }
            out.parsed_entries.push(entry);
        }
    }
    out
}

// ---- 00bf86a0: hex colour parse used by the markup FONT tag ----
/// Canon nibble math for one channel from two hex chars (already uppercased by caller path).
pub fn hex_channel(hi: char, lo: char) -> i32 {
    let hv = |c: char| -> i32 {
        if c.to_ascii_uppercase() >= 'A' {
            c.to_ascii_uppercase() as i32 - ('A' as i32 - 10)
        } else {
            c.to_ascii_uppercase() as i32 - '0' as i32
        }
    };
    let v = (hv(hi) << 4) + hv(lo);
    v.clamp(0, 255)
}

pub fn parse_hex_color(value: &str) -> Option<(i32, i32, i32)> {
    if value.len() != 6 {
        return None;
    }
    let chars: Vec<char> = value.chars().collect();
    Some((
        hex_channel(chars[0], chars[1]),
        hex_channel(chars[2], chars[3]),
        hex_channel(chars[4], chars[5]),
    ))
}

/// Font face matching over the 8 font slots (canon order).
pub fn match_font_face(value: &str, font_files: &[&str; 8], atoi_seam: i32) -> Option<i32> {
    for number in 0..8i32 {
        let name_match = value.eq_ignore_ascii_case(font_files[number as usize]);
        let num_match = number + 1 == atoi_seam;
        if name_match || num_match {
            return Some(number);
        }
    }
    None
}

/// Tag line accounting after the parameter loop (canon order).
pub fn tag_line_effect(
    tag: &str,
    tag_br: &str,
    tag_p: &str,
    tag_hr: &str,
    result_height: i32,
) -> (i32, bool) {
    // returns (lines_delta, line_rule)
    if tag == tag_br {
        (1, false)
    } else if tag == tag_p {
        (2, false)
    } else if tag == tag_hr {
        if result_height == i32::MAX {
            (2, false)
        } else {
            (0, true)
        }
    } else {
        (0, false)
    }
}
