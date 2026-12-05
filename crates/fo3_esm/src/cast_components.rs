//! Cast and component rows: the type-tag byte setter and
//! constructor, the three-column matrix fill, the lazy child
//! construction, the counted item table access, the runtime
//! cast field copies (byte and word forms), the one-based
//! byte write with its change notification, the name list
//! copy from a cast source, and the embedded name chain
//! drain.
//!
//! Runtime casts and virtual slots appear as traits or
//! supplied values, as in the other w01 modules: each carries
//! exactly the result the original branches on, the call is
//! declared and made, not re-implemented.

use crate::actor_base_accessors::NameSet;

/// A value carrying a single type-tag byte at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeTaggedValue {
    /// The type-tag byte.
    pub type_tag: u8,
}

impl TypeTaggedValue {
    /// A new value whose type tag starts at twelve. (The
    /// original constructor also installs its type identity,
    /// which the port's own type system carries.)
    pub fn new() -> Self {
        TypeTaggedValue { type_tag: 12 }
    }

    /// Set the type-tag byte to twelve.
    pub fn set_type_tag_twelve(&mut self) {
        self.type_tag = 12;
    }
}

/// A three-by-three matrix of floats, stored row-major:
/// entry [row][column] sits at row * 3 + column.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColumnMatrix {
    /// The nine entries, row-major.
    pub entries: [[f32; 3]; 3],
}

impl ColumnMatrix {
    /// Fill the matrix from three column points: the first
    /// point supplies column zero top to bottom, the second
    /// column one, the third column two. The stores run in
    /// that column order, each component copied as a single
    /// float. Returns the matrix itself.
    pub fn set_from_columns(
        &mut self,
        column0: [f32; 3],
        column1: [f32; 3],
        column2: [f32; 3],
    ) -> &mut Self {
        self.entries[0][0] = column0[0];
        self.entries[1][0] = column0[1];
        self.entries[2][0] = column0[2];
        self.entries[0][1] = column1[0];
        self.entries[1][1] = column1[1];
        self.entries[2][1] = column1[2];
        self.entries[0][2] = column2[0];
        self.entries[1][2] = column2[1];
        self.entries[2][2] = column2[2];
        self
    }
}

/// An owner holding a child block that is constructed on
/// first demand: the child slot sits at owner+0x14.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LazyChild<T> {
    /// The child block, once constructed.
    pub child: Option<T>,
}

impl<T> LazyChild<T> {
    /// Construct the child when the slot is still empty. The
    /// factory models the original's allocate-then-construct
    /// pair: it returns nothing when the allocation fails (the
    /// slot then stays empty and no construction runs), and
    /// the constructed child otherwise.
    pub fn ensure_child(&mut self, create: &dyn Fn() -> Option<T>) {
        if self.child.is_none() {
            self.child = create();
        }
    }
}

/// A counted table of pointer-sized items: the count is a
/// single byte, the items sit behind their own pointer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountedItems {
    /// The item count, held as one byte.
    pub count: u8,
    /// The item slots; the count bounds the readable prefix.
    pub items: Vec<usize>,
}

/// An owner whose item table pointer sits at owner+4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemTableOwner {
    /// The item table, when present.
    pub table: Option<CountedItems>,
}

impl ItemTableOwner {
    /// Read one item by index: no table, or an index at or
    /// past the byte count, yields zero; otherwise the item
    /// at that index is returned.
    pub fn item_at(&self, index: u32) -> usize {
        let table = match &self.table {
            Some(table) => table,
            None => return 0,
        };
        if index >= table.count as u32 {
            return 0;
        }
        table.items[index as usize]
    }
}

/// A cast source carrying a byte field at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteFieldSource {
    /// The byte field read through the cast.
    pub field_byte: u8,
}

/// An owner carrying a byte field at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteFieldOwner {
    /// The byte field.
    pub field_byte: u8,
}

impl ByteFieldOwner {
    /// Copy the byte field of a runtime-cast source into this
    /// owner's byte field. A failed cast (no source) leaves
    /// the field untouched.
    pub fn copy_field_byte_from(&mut self, source: Option<&ByteFieldSource>) {
        if let Some(source) = source {
            self.field_byte = source.field_byte;
        }
    }
}

/// The word-returning virtual slot a cast target answers.
pub trait SlotWordSource {
    /// The word the slot returns.
    fn slot_word(&self) -> u16;
}

/// An owner carrying a word field at offset +4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WordFieldOwner {
    /// The word field.
    pub field_word: u16,
}

impl WordFieldOwner {
    /// Store the word returned by a runtime-cast target's
    /// slot into this owner's word field. A failed cast (no
    /// target) leaves the field untouched.
    pub fn store_slot_word_from(&mut self, target: Option<&dyn SlotWordSource>) {
        if let Some(target) = target {
            self.field_word = target.slot_word();
        }
    }
}

/// The change-notification virtual slot a cast target
/// answers, called with a single integer argument.
pub trait ChangeNotifier {
    /// Receive the change notification.
    fn notify_changed(&self, argument: i32);
}

/// Write one byte into a byte block at the one-based index
/// (the byte lands at block + index - 1). The store always
/// runs. Afterwards, when the notify flag byte is non-zero
/// and the runtime cast of the block's owner produced a
/// target, the target is notified with argument 4.
pub fn write_byte_one_based(
    bytes: &mut [u8],
    index: i32,
    value: u8,
    notify_flag: u8,
    target: Option<&dyn ChangeNotifier>,
) {
    bytes[(index - 1) as usize] = value;
    if notify_flag != 0 {
        if let Some(target) = target {
            target.notify_changed(4);
        }
    }
}

/// One node of an embedded name chain: the text pointer at
/// node+0, the next pointer at node+4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameChainNode {
    /// The held text, when present.
    pub text: Option<String>,
    /// The next node, when present.
    pub next: Option<Box<NameChainNode>>,
}

/// A name chain whose head node is embedded in the owner:
/// the head's text sits at owner+4, its next at owner+8.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameChain {
    /// The embedded head node.
    pub head: NameChainNode,
}

impl NameChain {
    /// Drain the chain: while the head still has a next node
    /// or a text, the head's text is released; when a next
    /// node exists it is unlinked into the head (its text
    /// becomes the head's, its next becomes the head's) and
    /// the emptied node is released first, the old text
    /// second — the original's release order.
    pub fn drain(&mut self) {
        while self.head.next.is_some() || self.head.text.is_some() {
            let old_text = self.head.text.take();
            if let Some(mut node) = self.head.next.take() {
                self.head.next = node.next.take();
                self.head.text = node.text.take();
                drop(node);
            }
            drop(old_text);
        }
    }
}

/// An owner holding a name list at owner+4 (the ported name
/// set), filled by copying from a cast source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameListOwner {
    /// The held names, in insertion order.
    pub names: NameSet,
}

impl NameListOwner {
    /// Copy names from a runtime-cast source's node chain.
    /// A failed cast (no source) does nothing at all — in
    /// particular the reset is not called. Otherwise the
    /// owner's own virtual reset runs first (the seam), then
    /// the source chain is walked head first: each present
    /// text that this owner's list does not already contain
    /// (the ported containment test, case-insensitive,
    /// checked against the list as it grows) is copied and
    /// appended, in walk order.
    pub fn copy_names_from(
        &mut self,
        source: Option<&[Option<&str>]>,
        reset: &mut dyn FnMut(),
    ) {
        let source = match source {
            Some(source) => source,
            None => return,
        };
        reset();
        for text in source.iter().copied() {
            let text = match text {
                Some(text) => text,
                None => continue,
            };
            if self.names.contains_name(text) {
                continue;
            }
            self.names.names.push(text.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn type_tag_starts_and_resets_to_twelve() {
        let mut value = TypeTaggedValue::new();
        assert_eq!(value.type_tag, 12);
        value.type_tag = 3;
        value.set_type_tag_twelve();
        assert_eq!(value.type_tag, 12);
    }

    #[test]
    fn matrix_columns_land_in_column_order() {
        let mut matrix = ColumnMatrix::default();
        matrix.set_from_columns(
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
        );
        assert_eq!(
            matrix.entries,
            [[1.0, 4.0, 7.0], [2.0, 5.0, 8.0], [3.0, 6.0, 9.0]]
        );
    }

    #[test]
    fn lazy_child_constructs_once_and_stays_empty_on_failure() {
        let calls = Cell::new(0);
        let mut owner: LazyChild<u32> = LazyChild::default();
        owner.ensure_child(&|| {
            calls.set(calls.get() + 1);
            None
        });
        assert_eq!(owner.child, None);
        owner.ensure_child(&|| {
            calls.set(calls.get() + 1);
            Some(9)
        });
        assert_eq!(owner.child, Some(9));
        owner.ensure_child(&|| {
            calls.set(calls.get() + 1);
            Some(10)
        });
        assert_eq!(owner.child, Some(9));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn item_table_access_is_byte_count_bounded() {
        let mut owner = ItemTableOwner::default();
        assert_eq!(owner.item_at(0), 0);
        owner.table = Some(CountedItems {
            count: 2,
            items: vec![111, 222, 333],
        });
        assert_eq!(owner.item_at(0), 111);
        assert_eq!(owner.item_at(1), 222);
        assert_eq!(owner.item_at(2), 0);
        assert_eq!(owner.item_at(u32::MAX), 0);
    }

    #[test]
    fn byte_field_copy_needs_a_cast_source() {
        let mut owner = ByteFieldOwner { field_byte: 5 };
        owner.copy_field_byte_from(None);
        assert_eq!(owner.field_byte, 5);
        owner.copy_field_byte_from(Some(&ByteFieldSource { field_byte: 42 }));
        assert_eq!(owner.field_byte, 42);
    }

    struct FixedWord(u16);
    impl SlotWordSource for FixedWord {
        fn slot_word(&self) -> u16 {
            self.0
        }
    }

    #[test]
    fn slot_word_store_needs_a_cast_target() {
        let mut owner = WordFieldOwner { field_word: 7 };
        owner.store_slot_word_from(None);
        assert_eq!(owner.field_word, 7);
        owner.store_slot_word_from(Some(&FixedWord(0xbeef)));
        assert_eq!(owner.field_word, 0xbeef);
    }

    struct Recorder(Cell<i32>);
    impl ChangeNotifier for Recorder {
        fn notify_changed(&self, argument: i32) {
            self.0.set(argument);
        }
    }

    #[test]
    fn byte_write_stores_first_and_notifies_only_when_flagged() {
        let seen = Recorder(Cell::new(-1));
        let mut bytes = [0u8; 4];
        write_byte_one_based(&mut bytes, 2, 0xaa, 0, Some(&seen));
        assert_eq!(bytes, [0, 0xaa, 0, 0]);
        assert_eq!(seen.0.get(), -1);
        write_byte_one_based(&mut bytes, 1, 0xbb, 1, Some(&seen));
        assert_eq!(bytes, [0xbb, 0xaa, 0, 0]);
        assert_eq!(seen.0.get(), 4);
        write_byte_one_based(&mut bytes, 4, 0xcc, 1, None);
        assert_eq!(bytes, [0xbb, 0xaa, 0, 0xcc]);
        assert_eq!(seen.0.get(), 4);
    }

    fn chain(texts: &[Option<&str>]) -> NameChain {
        let mut head = NameChainNode::default();
        let mut tail = &mut head;
        for (index, text) in texts.iter().enumerate() {
            if index > 0 {
                tail.next = Some(Box::new(NameChainNode::default()));
                tail = tail.next.as_mut().unwrap();
            }
            tail.text = text.map(|text| text.to_string());
        }
        NameChain { head }
    }

    #[test]
    fn name_chain_drain_empties_every_node() {
        let mut empty = NameChain::default();
        empty.drain();
        assert_eq!(empty, NameChain::default());

        let mut single = chain(&[Some("only")]);
        single.drain();
        assert_eq!(single.head.text, None);
        assert_eq!(single.head.next, None);

        let mut many = chain(&[Some("a"), None, Some("c"), Some("d")]);
        many.drain();
        assert_eq!(many.head.text, None);
        assert_eq!(many.head.next, None);

        let mut textless = chain(&[None, Some("b")]);
        textless.drain();
        assert_eq!(textless.head.text, None);
        assert_eq!(textless.head.next, None);
    }

    #[test]
    fn name_copy_skips_present_and_missing_texts() {
        let resets = Cell::new(0);
        let mut owner = NameListOwner::default();
        owner.copy_names_from(None, &mut || resets.set(resets.get() + 1));
        assert_eq!(resets.get(), 0);
        assert!(owner.names.names.is_empty());

        owner.names.add_name("Alpha");
        let source: [Option<&str>; 5] = [
            Some("alpha"),
            None,
            Some("Beta"),
            Some("BETA"),
            Some("Gamma"),
        ];
        owner.copy_names_from(Some(&source), &mut || resets.set(resets.get() + 1));
        assert_eq!(resets.get(), 1);
        assert_eq!(owner.names.names, ["Alpha", "Beta", "Gamma"]);
    }
}
