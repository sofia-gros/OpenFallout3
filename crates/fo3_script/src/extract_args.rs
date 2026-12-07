//! The shared script argument evaluator: walks a compiled
//! command's parameter list against the argument bytes in the
//! script data, converting each argument and handing it to the
//! caller in order.
//!
//! The original is variadic; here the variadic outputs are an
//! ordered output list that the evaluator appends to. Which
//! outputs are produced — and, for the reference cases, whether
//! an output slot is consumed at all when a type check fails —
//! follows the original body element for element: some cases
//! take their output slot unconditionally and clear it first,
//! others take it only when the form's type matches.
//!
//! Callees that are separate work rows stay behind seams: the
//! numeric expression parser, the script's referenced-object
//! resolver, the reference-form-type predicate, the runtime
//! casts (spell / magic item / effect setting), the book
//! enchantment lookup, and the bad-parameter-type reporter.
//! The parameter type table (which types count as references)
//! is caller-supplied data, as in the original.

/// One parameter descriptor from a command's parameter list.
/// Only the type field is read by the evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParameterDescriptor {
    pub parameter_type: u32,
}

/// One row of the global parameter-type table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParameterTypeInfo {
    pub is_reference: bool,
}

/// A resolved script reference: the form it points at, the
/// form's type byte, and whether the form reports itself as a
/// reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedReference {
    pub form: usize,
    pub form_type: u8,
    pub is_reference: bool,
}

/// One produced output value, in consumption order.
#[derive(Debug, Clone, PartialEq)]
pub enum ExtractedValue {
    Form(usize),
    Integer(i32),
    Float(f32),
    Byte(u8),
    Text(Vec<u8>),
}

/// Cast targets for the cast seam.
pub const CAST_TARGET_SPELL: u8 = 0;
pub const CAST_TARGET_MAGIC_ITEM: u8 = 1;
pub const CAST_TARGET_EFFECT_SETTING: u8 = 2;

/// The seam context the evaluator runs against.
pub struct ExtractContext<'a> {
    /// The global parameter-type table.
    pub type_table: &'a [ParameterTypeInfo],
    /// Whether the script is in compiled form; uncompiled
    /// scripts parse but produce no outputs.
    pub script_compiled: bool,
    /// Resolves a script reference index to its form.
    pub resolve_reference: &'a mut dyn FnMut(i16) -> Option<ResolvedReference>,
    /// The reference-form-type predicate used by parameter
    /// types 3 and 50.
    pub is_reference_form_type: &'a mut dyn FnMut(u8) -> bool,
    /// Runtime cast of a form to a derived form kind; returns
    /// 0 when the cast fails. A null input yields null.
    pub cast_form: &'a mut dyn FnMut(usize, u8) -> usize,
    /// The enchantment attached to a book form; 0 when none.
    pub book_enchantment: &'a mut dyn FnMut(usize) -> usize,
    /// The numeric expression parser: reads at the offset,
    /// advances it, and yields the value; None on failure.
    pub parse_number: &'a mut dyn FnMut(&[u8], &mut usize) -> Option<f64>,
    /// Reports an unknown reference parameter type.
    pub report_bad_type: &'a mut dyn FnMut(u32),
}

fn read_i16(data: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([data[offset], data[offset + 1]])
}

/// Runs the evaluator. `parameters` is the command's parameter
/// list (None fails at once, before anything is read). `data`
/// is the script argument bytes and `offset` the running read
/// position, advanced exactly as the original advances it.
/// Produced outputs are appended to `outputs` in order.
/// Returns whether extraction succeeded; on failure the offset
/// and outputs are left wherever the failing step stopped,
/// exactly as the original leaves them.
pub fn extract_arguments(
    parameters: Option<&[ParameterDescriptor]>,
    data: &[u8],
    offset: &mut usize,
    context: &mut ExtractContext,
    outputs: &mut Vec<ExtractedValue>,
) -> bool {
    let parameters = match parameters {
        Some(parameters) => parameters,
        None => return false,
    };
    let count = read_i16(data, *offset);
    *offset += 2;
    let mut index: i16 = 0;
    while index < count {
        let parameter = parameters[index as usize];
        let parameter_type = parameter.parameter_type;
        let is_reference = context
            .type_table
            .get(parameter_type as usize)
            .map(|info| info.is_reference)
            .unwrap_or(false);
        if is_reference {
            if data[*offset] != b'r' {
                return false;
            }
            *offset += 1;
            let reference_index = read_i16(data, *offset);
            *offset += 2;
            let resolved = (context.resolve_reference)(reference_index);
            let reference = match (context.script_compiled, resolved) {
                (true, Some(reference)) if reference.form != 0 => reference,
                _ => return false,
            };
            if !extract_reference_argument(parameter_type, &reference, context, outputs) {
                return false;
            }
        } else {
            if !extract_value_argument(parameter_type, data, offset, context, outputs) {
                return false;
            }
        }
        index += 1;
    }
    true
}

/// Appends a form output slot holding 0 and returns its index.
fn take_form_slot(outputs: &mut Vec<ExtractedValue>) -> usize {
    outputs.push(ExtractedValue::Form(0));
    outputs.len() - 1
}

fn set_form_slot(outputs: &mut Vec<ExtractedValue>, slot: usize, form: usize) {
    outputs[slot] = ExtractedValue::Form(form);
}

fn form_slot_value(outputs: &[ExtractedValue], slot: usize) -> usize {
    match outputs[slot] {
        ExtractedValue::Form(form) => form,
        _ => 0,
    }
}

/// The reference-argument branch: the switch over the parameter
/// type. Returns false when the argument is invalid or the type
/// is unknown (after reporting it).
fn extract_reference_argument(
    parameter_type: u32,
    reference: &ResolvedReference,
    context: &mut ExtractContext,
    outputs: &mut Vec<ExtractedValue>,
) -> bool {
    let form = reference.form;
    let form_type = reference.form_type;
    let mut valid = false;
    match parameter_type {
        // Output taken and cleared first; the form is stored
        // only when it also reports itself as a reference, and
        // the whole case is gated on the reference-type
        // predicate.
        3 => {
            if (context.is_reference_form_type)(form_type) {
                let slot = take_form_slot(outputs);
                if reference.is_reference {
                    set_form_slot(outputs, slot, form);
                }
                if form_slot_value(outputs, slot) != 0 {
                    valid = true;
                }
            }
        }
        // Direct store (no clearing) when the predicate holds
        // or the type is 85.
        50 => {
            if (context.is_reference_form_type)(form_type) || form_type == 85 {
                let slot = take_form_slot(outputs);
                set_form_slot(outputs, slot, form);
                if form_slot_value(outputs, slot) != 0 {
                    valid = true;
                }
            }
        }
        // Cleared first; stored when the form is a reference or
        // of type 85.
        53 => {
            let slot = take_form_slot(outputs);
            if reference.is_reference || form_type == 85 {
                set_form_slot(outputs, slot, form);
            }
            if form_slot_value(outputs, slot) != 0 {
                valid = true;
            }
        }
        // Types 58..=64, through a cleared slot.
        4 | 24 | 26 => {
            if (58..=64).contains(&form_type) {
                let slot = take_form_slot(outputs);
                if (58..=64).contains(&form_type) {
                    set_form_slot(outputs, slot, form);
                }
                if form_slot_value(outputs, slot) != 0 {
                    valid = true;
                }
            }
        }
        // Types 59 and 60, direct store.
        6 => {
            if form_type == 59 || form_type == 60 {
                let slot = take_form_slot(outputs);
                set_form_slot(outputs, slot, form);
                if form_slot_value(outputs, slot) != 0 {
                    valid = true;
                }
            }
        }
        // Spell: cast first; on failure, fall back to a book
        // (form type 25) and its enchantment.
        7 => {
            let slot = take_form_slot(outputs);
            let casted = (context.cast_form)(form, CAST_TARGET_SPELL);
            set_form_slot(outputs, slot, casted);
            if casted != 0 {
                valid = true;
            } else {
                // The fallback stores the book pointer itself
                // (a reinterpretation, not a second cast), and
                // validity comes from the book's enchantment.
                let book = if form_type == 25 { form } else { 0 };
                set_form_slot(outputs, slot, book);
                if book != 0 && (context.book_enchantment)(book) != 0 {
                    valid = true;
                }
            }
        }
        // Magic item: plain cast.
        11 => {
            let slot = take_form_slot(outputs);
            let casted = (context.cast_form)(form, CAST_TARGET_MAGIC_ITEM);
            set_form_slot(outputs, slot, casted);
            if casted != 0 {
                valid = true;
            }
        }
        // Effect setting: plain cast.
        31 => {
            let slot = take_form_slot(outputs);
            let casted = (context.cast_form)(form, CAST_TARGET_EFFECT_SETTING);
            set_form_slot(outputs, slot, casted);
            if casted != 0 {
                valid = true;
            }
        }
        // Cleared first; stored only when the form reports
        // itself as a reference.
        21 => {
            let slot = take_form_slot(outputs);
            if reference.is_reference {
                set_form_slot(outputs, slot, form);
            }
            if form_slot_value(outputs, slot) != 0 {
                valid = true;
            }
        }
        // Cleared first; stored for the listed types.
        25 => {
            let slot = take_form_slot(outputs);
            if form_type == 42 || form_type == 43 {
                set_form_slot(outputs, slot, form);
            }
            if form_slot_value(outputs, slot) != 0 {
                valid = true;
            }
        }
        35 => {
            let slot = take_form_slot(outputs);
            if form_type == 42 || form_type == 8 {
                set_form_slot(outputs, slot, form);
            }
            if form_slot_value(outputs, slot) != 0 {
                valid = true;
            }
        }
        56 => {
            let slot = take_form_slot(outputs);
            if form_type == 42 || form_type == 45 {
                set_form_slot(outputs, slot, form);
            }
            if form_slot_value(outputs, slot) != 0 {
                valid = true;
            }
        }
        57 => {
            let slot = take_form_slot(outputs);
            if form_type == 43 || form_type == 44 {
                set_form_slot(outputs, slot, form);
            }
            if form_slot_value(outputs, slot) != 0 {
                valid = true;
            }
        }
        // Any form at all, direct store.
        61 => {
            if form != 0 {
                let slot = take_form_slot(outputs);
                set_form_slot(outputs, slot, form);
                if form_slot_value(outputs, slot) != 0 {
                    valid = true;
                }
            }
        }
        // Single-type direct-store cases: parameter type ->
        // required form type.
        9 => return direct_type_case(57, form_type, form, outputs),
        27 => return direct_type_case(65, form_type, form, outputs),
        12 => return direct_type_case(13, form_type, form, outputs),
        54 => return direct_type_case(102, form_type, form, outputs),
        13 => return direct_type_case(69, form_type, form, outputs),
        14 => return direct_type_case(71, form_type, form, outputs),
        15 => return direct_type_case(12, form_type, form, outputs),
        47 => return direct_type_case(97, form_type, form, outputs),
        16 => return direct_type_case(7, form_type, form, outputs),
        17 => return direct_type_case(8, form_type, form, outputs),
        19 => return direct_type_case(6, form_type, form, outputs),
        29 => return direct_type_case(73, form_type, form, outputs),
        30 => return direct_type_case(74, form_type, form, outputs),
        33 => return direct_type_case(53, form_type, form, outputs),
        42 => return direct_type_case(84, form_type, form, outputs),
        43 => return direct_type_case(83, form_type, form, outputs),
        34 => return direct_type_case(42, form_type, form, outputs),
        36 => return direct_type_case(79, form_type, form, outputs),
        37 => return direct_type_case(85, form_type, form, outputs),
        38 => return direct_type_case(5, form_type, form, outputs),
        39 => return direct_type_case(86, form_type, form, outputs),
        40 => return direct_type_case(49, form_type, form, outputs),
        49 => return direct_type_case(98, form_type, form, outputs),
        58 => return direct_type_case(45, form_type, form, outputs),
        59 => return direct_type_case(44, form_type, form, outputs),
        60 => return direct_type_case(52, form_type, form, outputs),
        // Type 39 or 85, direct store.
        20 => {
            if form_type == 39 || form_type == 85 {
                let slot = take_form_slot(outputs);
                set_form_slot(outputs, slot, form);
                if form_slot_value(outputs, slot) != 0 {
                    valid = true;
                }
            }
        }
        _ => {
            (context.report_bad_type)(parameter_type);
            return false;
        }
    }
    valid
}

/// A single-type reference case: when the form's type matches,
/// the output slot is taken and the form stored; validity is
/// the stored value being non-null.
fn direct_type_case(
    required: u8,
    form_type: u8,
    form: usize,
    outputs: &mut Vec<ExtractedValue>,
) -> bool {
    if form_type == required {
        let slot = take_form_slot(outputs);
        set_form_slot(outputs, slot, form);
        if form_slot_value(outputs, slot) != 0 {
            return true;
        }
    }
    false
}

/// The non-reference branch: strings, numbers, bytes, and the
/// short-valued types. Returns false on a parse failure or an
/// unknown type.
fn extract_value_argument(
    parameter_type: u32,
    data: &[u8],
    offset: &mut usize,
    context: &mut ExtractContext,
    outputs: &mut Vec<ExtractedValue>,
) -> bool {
    match parameter_type {
        // Length-prefixed string: the bytes are copied out
        // (with a terminator in the original's buffer) only for
        // compiled scripts; the offset always advances.
        0 => {
            let length = read_i16(data, *offset);
            *offset += 2;
            if context.script_compiled {
                let start = *offset;
                let text = data[start..start + length as usize].to_vec();
                outputs.push(ExtractedValue::Text(text));
            }
            *offset += length as usize;
        }
        // Integer through the numeric parser.
        1 | 23 => {
            match (context.parse_number)(data, offset) {
                Some(value) => {
                    if context.script_compiled {
                        outputs.push(ExtractedValue::Integer(value as i32));
                    }
                }
                None => return false,
            }
        }
        // Float through the numeric parser.
        2 => {
            match (context.parse_number)(data, offset) {
                Some(value) => {
                    if context.script_compiled {
                        outputs.push(ExtractedValue::Float(value as f32));
                    }
                }
                None => return false,
            }
        }
        // Single byte.
        8 => {
            if context.script_compiled {
                outputs.push(ExtractedValue::Byte(data[*offset]));
            }
            *offset += 1;
        }
        // Short read as an integer.
        5 | 41 | 51 | 52 | 55 | 28 | 10 | 18 => {
            let value = read_i16(data, *offset);
            *offset += 2;
            if context.script_compiled {
                outputs.push(ExtractedValue::Integer(value as i32));
            }
        }
        // Short read as a byte.
        32 => {
            let value = read_i16(data, *offset);
            *offset += 2;
            if context.script_compiled {
                outputs.push(ExtractedValue::Byte(value as u8));
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_table(reference_types: &[u32]) -> Vec<ParameterTypeInfo> {
        let mut table = vec![ParameterTypeInfo::default(); 64];
        for &t in reference_types {
            table[t as usize].is_reference = true;
        }
        table
    }

    struct Harness {
        resolved: Option<ResolvedReference>,
        predicate: bool,
        cast_result: usize,
        enchantment: usize,
        number: Option<f64>,
        bad_types: Vec<u32>,
    }

    impl Harness {
        fn run(
            &mut self,
            parameters: Option<&[ParameterDescriptor]>,
            data: &[u8],
            offset: &mut usize,
            compiled: bool,
            table: &[ParameterTypeInfo],
            outputs: &mut Vec<ExtractedValue>,
        ) -> bool {
            let resolved = self.resolved;
            let predicate = self.predicate;
            let cast_result = self.cast_result;
            let enchantment = self.enchantment;
            let number = self.number;
            let bad = &mut self.bad_types;
            let mut context = ExtractContext {
                type_table: table,
                script_compiled: compiled,
                resolve_reference: &mut move |_| resolved,
                is_reference_form_type: &mut move |_| predicate,
                cast_form: &mut move |_, _| cast_result,
                book_enchantment: &mut move |_| enchantment,
                parse_number: &mut move |_, off| {
                    *off += 2;
                    number
                },
                report_bad_type: &mut move |t| bad.push(t),
            };
            extract_arguments(parameters, data, offset, &mut context, outputs)
        }
    }

    fn params(types: &[u32]) -> Vec<ParameterDescriptor> {
        types
            .iter()
            .map(|&parameter_type| ParameterDescriptor { parameter_type })
            .collect()
    }

    #[test]
    fn null_parameters_fail_before_reading() {
        let mut h = Harness { resolved: None, predicate: false, cast_result: 0, enchantment: 0, number: None, bad_types: Vec::new() };
        let mut offset = 0;
        let mut outputs = Vec::new();
        assert!(!h.run(None, &[1, 0], &mut offset, true, &type_table(&[]), &mut outputs));
        assert_eq!(offset, 0);
    }

    #[test]
    fn string_and_short_and_byte_values() {
        let mut h = Harness { resolved: None, predicate: false, cast_result: 0, enchantment: 0, number: None, bad_types: Vec::new() };
        // count=3; string len 2 "hi"; short -3; byte 0x7f
        let data = [3, 0, 2, 0, b'h', b'i', 0xfd, 0xff, 0x7f];
        let mut offset = 0;
        let mut outputs = Vec::new();
        let table = type_table(&[]);
        assert!(h.run(Some(&params(&[0, 5, 8])), &data, &mut offset, true, &table, &mut outputs));
        assert_eq!(
            outputs,
            vec![
                ExtractedValue::Text(vec![b'h', b'i']),
                ExtractedValue::Integer(-3),
                ExtractedValue::Byte(0x7f),
            ]
        );
        assert_eq!(offset, data.len());
    }

    #[test]
    fn uncompiled_parses_but_produces_nothing() {
        let mut h = Harness { resolved: None, predicate: false, cast_result: 0, enchantment: 0, number: Some(2.5), bad_types: Vec::new() };
        // count=2; number slot (parser advances 2); short 9
        let data = [2, 0, 0, 0, 9, 0];
        let mut offset = 0;
        let mut outputs = Vec::new();
        let table = type_table(&[]);
        assert!(h.run(Some(&params(&[1, 10])), &data, &mut offset, false, &table, &mut outputs));
        assert!(outputs.is_empty());
        assert_eq!(offset, data.len());
    }

    #[test]
    fn reference_marker_and_resolution_gate() {
        let mut h = Harness {
            resolved: Some(ResolvedReference { form: 0x500, form_type: 13, is_reference: false }),
            predicate: false, cast_result: 0, enchantment: 0, number: None, bad_types: Vec::new(),
        };
        let table = type_table(&[12]);
        // count=1; 'r'; ref index 4
        let data = [1, 0, b'r', 4, 0];
        let mut offset = 0;
        let mut outputs = Vec::new();
        assert!(h.run(Some(&params(&[12])), &data, &mut offset, true, &table, &mut outputs));
        assert_eq!(outputs, vec![ExtractedValue::Form(0x500)]);
        // wrong marker fails
        let data2 = [1, 0, b'x', 4, 0];
        let mut offset2 = 0;
        let mut outputs2 = Vec::new();
        assert!(!h.run(Some(&params(&[12])), &data2, &mut offset2, true, &table, &mut outputs2));
        // unresolved reference fails
        h.resolved = None;
        let mut offset3 = 0;
        let mut outputs3 = Vec::new();
        assert!(!h.run(Some(&params(&[12])), &data, &mut offset3, true, &table, &mut outputs3));
    }

    #[test]
    fn type_mismatch_consumes_no_slot_for_direct_cases() {
        let mut h = Harness {
            resolved: Some(ResolvedReference { form: 0x500, form_type: 99, is_reference: false }),
            predicate: false, cast_result: 0, enchantment: 0, number: None, bad_types: Vec::new(),
        };
        let table = type_table(&[12]);
        let data = [1, 0, b'r', 4, 0];
        let mut offset = 0;
        let mut outputs = Vec::new();
        assert!(!h.run(Some(&params(&[12])), &data, &mut offset, true, &table, &mut outputs));
        assert!(outputs.is_empty(), "direct case must not consume on mismatch");
    }

    #[test]
    fn cleared_slot_cases_consume_even_on_mismatch() {
        let mut h = Harness {
            resolved: Some(ResolvedReference { form: 0x500, form_type: 99, is_reference: false }),
            predicate: false, cast_result: 0, enchantment: 0, number: None, bad_types: Vec::new(),
        };
        let table = type_table(&[21]);
        let data = [1, 0, b'r', 4, 0];
        let mut offset = 0;
        let mut outputs = Vec::new();
        assert!(!h.run(Some(&params(&[21])), &data, &mut offset, true, &table, &mut outputs));
        assert_eq!(outputs, vec![ExtractedValue::Form(0)]);
    }

    #[test]
    fn spell_fallback_through_book_enchantment() {
        let mut h = Harness {
            resolved: Some(ResolvedReference { form: 0x600, form_type: 25, is_reference: false }),
            predicate: false, cast_result: 0, enchantment: 0x700, number: None, bad_types: Vec::new(),
        };
        let table = type_table(&[7]);
        let data = [1, 0, b'r', 4, 0];
        let mut offset = 0;
        let mut outputs = Vec::new();
        assert!(h.run(Some(&params(&[7])), &data, &mut offset, true, &table, &mut outputs));
        assert_eq!(outputs, vec![ExtractedValue::Form(0x600)]);
        // without an enchantment the same shape fails
        h.enchantment = 0;
        let mut offset2 = 0;
        let mut outputs2 = Vec::new();
        assert!(!h.run(Some(&params(&[7])), &data, &mut offset2, true, &table, &mut outputs2));
    }

    #[test]
    fn unknown_reference_type_reports_and_fails() {
        let mut h = Harness {
            resolved: Some(ResolvedReference { form: 0x500, form_type: 1, is_reference: false }),
            predicate: false, cast_result: 0, enchantment: 0, number: None, bad_types: Vec::new(),
        };
        let table = type_table(&[22]);
        let data = [1, 0, b'r', 4, 0];
        let mut offset = 0;
        let mut outputs = Vec::new();
        assert!(!h.run(Some(&params(&[22])), &data, &mut offset, true, &table, &mut outputs));
        assert_eq!(h.bad_types, vec![22]);
    }
}
