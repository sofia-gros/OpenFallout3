//! Font and text helpers: per-font line padding, smart-quote normalisation,
//! character classification, and small linked-structure walks.

/// Line padding for a font index: 3 -> 6.0, 7 -> 2.0, 2 or 6 -> 4.0,
/// anything else -> 0.0.
pub fn font_line_padding(font: i32) -> f32 {
    let mut padding = 0.0f32;
    match font {
        3 => padding = 6.0,
        7 => padding = 2.0,
        2 | 6 => padding = 4.0,
        _ => {}
    }
    padding
}

/// Maps curly quote bytes to straight quotes in place: 0x91/0x92 become
/// an apostrophe, 0x93/0x94 become a double quote.
pub fn normalize_smart_quotes(byte: &mut u8) {
    match *byte {
        145 | 146 => *byte = 0x27,
        147 | 148 => *byte = 0x22,
        _ => {}
    }
}

/// Character class for the text layout scanner.
pub fn char_class(character: i32) -> i32 {
    let c = character as i8;
    match c {
        0 => 0x20,
        60 | 123 => 1,
        62 | 125 => 2,
        34 | 39 => 8,
        61 => 0x10,
        _ => {
            if c > 32 {
                return 0;
            }
            4
        }
    }
}

/// One node of the singly linked value list used by the nth-value walk.
pub struct LinkNode {
    pub value: i32,
    pub next: Option<usize>,
}

/// Walks `count` links from the node at `link_index` in `nodes` and returns
/// the value there, or -1 when the walk runs off the list.
pub fn linked_value_at(nodes: &[LinkNode], link_index: usize, count: i32) -> i32 {
    let mut current = Some(link_index);
    for _ in 0..count {
        match current {
            None => break,
            Some(i) => current = nodes[i].next,
        }
    }
    match current {
        Some(i) => nodes[i].value,
        None => -1,
    }
}

/// Advances while the current node and the two following links all exist;
/// returns the index where the walk stops.
pub fn penultimate_index(nexts: &[Option<usize>], start: usize) -> usize {
    let mut current = start;
    loop {
        let next = nexts[current];
        let after = next.and_then(|n| nexts[n]);
        if next.is_some() && after.is_some() {
            current = next.unwrap();
        } else {
            return current;
        }
    }
}

/// Counts runs with empty text whose font matches, across all lines.
pub struct TextRun<'a> {
    pub text: Option<&'a [u8]>,
    pub font: u32,
}
pub struct TextLine<'a> {
    pub runs: Vec<TextRun<'a>>,
}

pub fn count_empty_runs_with_font(lines: &[TextLine], font: u32) -> i32 {
    let mut count = 0i32;
    for line in lines {
        for run in &line.runs {
            let empty = match run.text {
                None => true,
                Some(t) => t.is_empty() || t[0] == 0,
            };
            if empty && run.font == font {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_table() {
        assert_eq!(font_line_padding(3), 6.0);
        assert_eq!(font_line_padding(7), 2.0);
        assert_eq!(font_line_padding(2), 4.0);
        assert_eq!(font_line_padding(6), 4.0);
        assert_eq!(font_line_padding(1), 0.0);
        assert_eq!(font_line_padding(8), 0.0);
    }

    #[test]
    fn smart_quotes() {
        let mut b = 145u8;
        normalize_smart_quotes(&mut b);
        assert_eq!(b, 0x27);
        let mut b = 148u8;
        normalize_smart_quotes(&mut b);
        assert_eq!(b, 0x22);
        let mut b = b'a';
        normalize_smart_quotes(&mut b);
        assert_eq!(b, b'a');
    }

    #[test]
    fn classes() {
        assert_eq!(char_class(0), 0x20);
        assert_eq!(char_class('<' as i32), 1);
        assert_eq!(char_class('{' as i32), 1);
        assert_eq!(char_class('>' as i32), 2);
        assert_eq!(char_class('"' as i32), 8);
        assert_eq!(char_class('=' as i32), 0x10);
        assert_eq!(char_class('a' as i32), 0);
        assert_eq!(char_class(' ' as i32), 4);
        assert_eq!(char_class('\t' as i32), 4);
    }

    #[test]
    fn linked_walks() {
        let nodes = vec![
            LinkNode { value: 10, next: Some(1) },
            LinkNode { value: 20, next: Some(2) },
            LinkNode { value: 30, next: None },
        ];
        assert_eq!(linked_value_at(&nodes, 0, 0), 10);
        assert_eq!(linked_value_at(&nodes, 0, 2), 30);
        assert_eq!(linked_value_at(&nodes, 0, 3), -1);
        let nexts = vec![Some(1), Some(2), Some(3), None];
        assert_eq!(penultimate_index(&nexts, 0), 2);
    }

    #[test]
    fn empty_run_count() {
        let lines = vec![
            TextLine { runs: vec![TextRun { text: None, font: 5 }, TextRun { text: Some(b"x"), font: 5 }] },
            TextLine { runs: vec![TextRun { text: Some(b""), font: 5 }, TextRun { text: None, font: 6 }] },
        ];
        assert_eq!(count_empty_runs_with_font(&lines, 5), 2);
        assert_eq!(count_empty_runs_with_font(&lines, 6), 1);
    }
}
