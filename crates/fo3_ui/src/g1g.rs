//! Group g1g: text layout / word wrap (00bf6b80).

pub struct GlyphMetric {
    pub spacing: f32,
    pub width: f32,
    pub height: f32,
}

pub struct WrapInfo {
    pub width: i32,
    pub height: i32,
    pub last_line: i32,
    pub first_line: i32,
    pub newline: u8,
    pub length: usize,
    pub line_widths: Vec<i32>,
    pub text: Vec<u8>,
}

pub struct WrapSeams<'a> {
    pub glyph: &'a dyn Fn(u8) -> GlyphMetric,
    pub line_height: f32,
    pub padding: f32,
    /// Entity resolution seam: (name, negated) -> Option<expanded bytes>.
    pub entity: &'a dyn Fn(&str, bool) -> Option<Vec<u8>>,
    pub icon_widths: &'a [(f32, f32)], // (width, spacing) per icon index
}

fn normalize_smart_quotes(c: &mut u8) {
    // Canon seam normalises 0x91..0x94 style bytes; identity for other bytes
    // is preserved by the seam in the port model.
    let _ = c;
}

pub fn layout_text(text: Option<&[u8]>, info: &mut WrapInfo, seams: &WrapSeams) {
    let text = match text {
        Some(t) => t,
        None => return,
    };
    if info.width <= 0 {
        info.width = i32::MAX;
    }
    if info.height <= 0 {
        info.height = i32::MAX;
    }
    if info.last_line <= 0 {
        info.last_line = i32::MAX;
    }
    let space = (seams.glyph)(b' ');
    let mut total_height = space.height;
    // ---- entity expansion pass ----
    let mut buf: Vec<u8> = text.to_vec();
    let mut out: Vec<u8> = Vec::new();
    let mut changed = false;
    let mut i = 0usize;
    while i < buf.len() {
        if buf[i] == b'&' {
            let mut start = 1usize;
            let mut flag = true;
            if buf.get(i + 1) == Some(&b'-') {
                flag = false;
                start = 2;
            }
            let mut name: Vec<u8> = Vec::new();
            let mut n = 0usize;
            while let Some(&ch) = buf.get(i + start + n) {
                if n >= 0x7f || buf.get(i + n) == Some(&b';') || buf.get(i + n) == Some(&b'\n')
                    || buf.get(i + n) == Some(&info.newline)
                {
                    break;
                }
                name.push(ch);
                n += 1;
            }
            let name_cut = if n >= start { n - start } else { 0 };
            let name_str = String::from_utf8_lossy(&name[..name_cut.min(name.len())]).into_owned();
            let mut name_len = name_str.len() as i32 + 1;
            if buf.get(i + n) == Some(&b';') {
                name_len += start as i32;
            }
            match (seams.entity)(&name_str, flag) {
                Some(entity) => {
                    for &b in &entity {
                        out.push(b);
                    }
                    i += name_len.max(1) as usize;
                }
                None => {
                    out.push(buf[i]);
                    i += 1;
                }
            }
            changed = true;
        } else {
            out.push(buf[i]);
            i += 1;
        }
    }
    if changed {
        buf = out.clone();
    }
    // ---- wrap pass ----
    let len = buf.len();
    let mut out: Vec<u8> = Vec::new();
    let mut out_len = 0usize;
    let mut icon_index = 0usize;
    let mut last_break = 0usize;
    let mut width_before_space = 0i32;
    let mut width_at_space = 0i32;
    let mut line_width = 0i32;
    let mut max_width = 0i32;
    let mut lines = 1i32;
    let max_lines = info.last_line;
    let mut soft_hyphen = false;
    let push_out = |out: &mut Vec<u8>, out_len: &mut usize, b: u8| {
        if *out_len < out.len() {
            out[*out_len] = b;
        } else {
            out.push(b);
        }
        *out_len += 1;
    };
    let mut j = 0usize;
    while j < len {
        if buf[j] == 0 {
            break;
        }
        if buf[j] == info.newline {
            push_out(&mut out, &mut out_len, info.newline);
            total_height += seams.line_height + seams.padding;
            info.line_widths.push(line_width);
            if max_width <= line_width {
                max_width = line_width;
            }
            line_width = 0;
            last_break = 0;
            lines += 1;
        } else if buf[j] == b'\t' {
            line_width = (line_width / 75 + 1) * 75;
            j += 1;
            continue;
        } else {
            let mut c = buf[j];
            normalize_smart_quotes(&mut c);
            let mut letter = (seams.glyph)(c);
            if c == 1 {
                if let Some((w, s)) = seams.icon_widths.get(icon_index) {
                    letter.width = *w;
                    letter.spacing = *s;
                }
                icon_index += 1;
            }
            let w = (letter.spacing + letter.width) as i32;
            line_width += w;
            if c == b' ' {
                last_break = out_len;
                width_before_space = line_width - w;
                width_at_space = line_width;
                soft_hyphen = false;
            } else if c == b'~' {
                last_break = out_len;
                width_before_space = line_width;
                width_at_space = line_width;
                soft_hyphen = true;
                line_width -= w;
            }
            if line_width > info.width {
                if last_break != 0 {
                    if soft_hyphen {
                        soft_hyphen = false;
                        // insert '-' and newline at last_break (canon shifts by 2)
                        while out.len() < out_len + 2 {
                            out.push(0);
                        }
                        out.copy_within(last_break..out_len, last_break + 2);
                        out[last_break + 1] = b'\n';
                        out[last_break] = b'-';
                        out_len += 2;
                        let dash = (seams.glyph)(b'-');
                        total_height += seams.line_height + seams.padding;
                        line_width -= (dash.spacing + dash.width) as i32;
                        info.line_widths.push(line_width);
                        if max_width <= line_width {
                            max_width = line_width;
                        }
                        last_break = 0;
                        lines += 1;
                        // canon then re-reads out[last_break-1] with last_break==0 (UB, recorded)
                        line_width = w;
                    } else {
                        if last_break == out_len {
                            c = info.newline;
                        } else {
                            out[last_break] = info.newline;
                        }
                        total_height += seams.line_height + seams.padding;
                        info.line_widths.push(width_before_space);
                        if max_width <= width_before_space {
                            max_width = width_before_space;
                        }
                        last_break = 0;
                        lines += 1;
                        line_width -= width_at_space;
                    }
                } else {
                    // hard split: shift last two bytes, insert "-\n" pattern per canon
                    while out.len() <= out_len + 2 {
                        out.push(0);
                    }
                    out[out_len + 2] = *out.get(out_len).unwrap_or(&0);
                    out[out_len + 1] = *out.get(out_len.wrapping_sub(1)).unwrap_or(&0);
                    out[out_len] = b'\n';
                    if out_len >= 1 {
                        out[out_len - 1] = b'-';
                    }
                    out_len += 2;
                    let dash = (seams.glyph)(b'-');
                    total_height += seams.line_height + seams.padding;
                    line_width -= (dash.spacing + dash.width) as i32;
                    info.line_widths.push(line_width);
                    if max_width <= line_width {
                        max_width = line_width;
                    }
                    last_break = 0;
                    lines += 1;
                    line_width = w;
                }
            }
            if c != b'~' {
                push_out(&mut out, &mut out_len, c);
            }
        }
        if max_lines > 0 && lines > max_lines && out_len > 0 {
            while out_len > 0 && out[out_len] != info.newline {
                out_len -= 1;
            }
            total_height -= seams.line_height + seams.padding;
            break;
        }
        j += 1;
    }
    out.truncate(out_len + 1.max(0));
    // ---- first-line filter ----
    if out.first().copied().unwrap_or(0) != 0 && info.first_line != 0 {
        let mut filtered: Vec<u8> = Vec::new();
        let mut line = 0i32;
        for s in 0..out_len {
            if line >= info.first_line && line < info.last_line {
                filtered.push(out[s]);
            }
            if out[s] == b'\n' {
                line += 1;
            }
        }
        out = filtered;
        out_len = out.len();
    }
    if out.first().copied().unwrap_or(0) == 0 {
        out = vec![b' '];
        total_height = space.height;
        out_len = 1;
        lines = 1;
        line_width = space.width as i32;
    }
    info.line_widths.push(line_width);
    if max_width <= line_width {
        max_width = line_width;
    }
    out.truncate(out_len);
    info.text = out;
    info.width = max_width;
    info.height = total_height as i32;
    info.last_line = lines;
    info.first_line = 0;
    info.length = out_len;
}
