//! Bit-range assignment over a bit container (ledger S023:106).
//! The container descriptor carries, in order, the bit count, a
//! spare word, the base address token and the limit address token —
//! the original reads descriptor words 0, 2 and 3. Word addresses
//! are byte-address tokens; the word under a token is found in the
//! container's word storage by `(addr - base) / 4`.

/// Bit container descriptor plus its word storage.
pub struct BitContainer {
    pub present: bool,
    pub bit_count: u32,
    pub base_addr: usize,
    pub limit_addr: usize,
    pub words: Vec<u32>,
}

impl BitContainer {
    fn word_mut(&mut self, addr: usize) -> Option<&mut u32> {
        if addr < self.base_addr {
            return None;
        }
        let idx = (addr - self.base_addr) / 4;
        self.words.get_mut(idx)
    }
    /// The shared offset computation used three times in the body:
    /// validate base <= limit (else the invalid seam), compute
    /// diff = (char*)word - (char*)base, index = diff >> 2,
    /// offset = (index as u32) << 5, then offset += extra.
    fn offset_for(&self, word_addr: usize, extra: u32, invalid: fn()) -> u32 {
        let base = self.base_addr;
        if base > self.limit_addr {
            invalid();
        }
        let diff = (word_addr as i64 - base as i64) as i32;
        let index = diff >> 2;
        let mut offset = ((index as u32) << 5) as u32;
        offset = offset.wrapping_add(extra);
        offset
    }
}

/// Assign trace: the flag byte pointer never advances — the same
/// byte is tested every iteration. While the current (word, bit)
/// differs from the end (word, bit) in either component:
/// a null container calls the invalid seam; then, when the flag
/// byte is non-zero, after the null checks the bit
/// `1 << bit` is set in the current word, otherwise it is cleared —
/// both branches first recompute the offset (with the bit index)
/// and call the invalid seam when it reaches the bit count.
/// Afterwards the offset is recomputed once more with bit + 1:
/// when it is still within the count the advance is taken directly,
/// otherwise the invalid seam is called first and the advance is
/// taken anyway. Advance: bit < 0x1f increments the bit, else the
/// bit resets to 0 and the word address moves one word forward.
/// The null-container dereferences of the original after a failed
/// check are not modelled; with `present == false` the checks fire
/// and the storage accesses are skipped (the original's check entry
/// does not return in practice).
#[allow(clippy::too_many_arguments)]
pub fn assign_bit_range(
    container: &mut BitContainer,
    mut word_addr: usize,
    mut bit: u32,
    end_word_addr: usize,
    end_bit: u32,
    flag: u8,
    invalid: fn(),
) {
    while word_addr != end_word_addr || bit != end_bit {
        if !container.present {
            invalid();
        }
        if flag != 0 {
            if !container.present || word_addr == 0 {
                invalid();
            }
            let offset = container.offset_for(word_addr, bit, invalid);
            if offset >= container.bit_count {
                invalid();
            }
            if container.present {
                if let Some(w) = container.word_mut(word_addr) {
                    *w |= 1u32 << bit;
                }
            }
        } else {
            if !container.present || word_addr == 0 {
                invalid();
            }
            let offset = container.offset_for(word_addr, bit, invalid);
            if offset >= container.bit_count {
                invalid();
            }
            if container.present {
                if let Some(w) = container.word_mut(word_addr) {
                    *w &= !(1u32 << bit);
                }
            }
        }
        let offset = container.offset_for(word_addr, bit + 1, invalid);
        if offset > container.bit_count {
            invalid();
        }
        if bit < 0x1f {
            bit += 1;
        } else {
            bit = 0;
            word_addr += 4;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    fn take() -> Vec<String> {
        std::mem::take(&mut *LOG.lock().unwrap())
    }
    fn invalid() {
        LOG.lock().unwrap().push("invalid".into());
    }

    fn container() -> BitContainer {
        BitContainer {
            present: true,
            bit_count: 64,
            base_addr: 0x1000,
            limit_addr: 0x1008,
            words: vec![0, 0],
        }
    }

    #[test]
    fn set_bits_within_word() {
        take();
        let mut c = container();
        assign_bit_range(&mut c, 0x1000, 2, 0x1000, 5, 1, invalid);
        assert_eq!(c.words[0], 0b11100);
        assert_eq!(c.words[1], 0);
        assert!(take().is_empty());
    }

    #[test]
    fn clear_bits_and_cross_word() {
        take();
        let mut c = container();
        c.words = vec![u32::MAX, u32::MAX];
        // bits 30,31 of word0 and bit 0 of word1 cleared
        assign_bit_range(&mut c, 0x1000, 30, 0x1004, 1, 0, invalid);
        assert_eq!(c.words[0], 0x3FFF_FFFF);
        assert_eq!(c.words[1], u32::MAX - 1);
        assert!(take().is_empty());
    }

    #[test]
    fn empty_range_no_calls() {
        take();
        let mut c = container();
        assign_bit_range(&mut c, 0x1000, 3, 0x1000, 3, 1, invalid);
        assert_eq!(c.words, vec![0, 0]);
        assert!(take().is_empty());
    }

    #[test]
    fn set_full_word() {
        take();
        let mut c = container();
        assign_bit_range(&mut c, 0x1000, 0, 0x1004, 0, 1, invalid);
        assert_eq!(c.words[0], u32::MAX);
        assert!(take().is_empty());
    }
}
