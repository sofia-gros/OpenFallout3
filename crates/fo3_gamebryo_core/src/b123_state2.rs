//! 状態・大域まわりの下書き群（分割その2）。

/// VA 0076a850: 73 要素を走査し、有効なものの連番表と総数を作る。
pub fn build_index_table(entries: &[Option<u32>; 73]) -> ([i32; 73], i32) {
    let mut table = [73i32; 73];
    let mut count = 0i32;
    for i in 0..73 {
        match entries[i] {
            Some(flags) if flags & 1 != 0 => {
                table[i] = count;
                count += 1;
            }
            _ => {
                table[i] = 73;
            }
        }
    }
    (table, count)
}

/// VA 0076a8b0: キーが 0x48 以下で、表引きした先に要素があれば解放して 0 にする。
pub fn release_indexed(
    table: &[i32; 73],
    arr: &mut [Option<usize>],
    has_arr: bool,
    k: u32,
    mut release: impl FnMut(usize),
) {
    if k <= 0x48 && has_arr {
        let idx = table[k as usize];
        if idx < 0x49 {
            if let Some(v) = arr[idx as usize] {
                release(v);
                arr[idx as usize] = None;
            }
        }
    }
}

/// VA 007664a0: id で対象を引き、適用可能なら状態を 3 にする。
pub fn set_state3(object: Option<&mut (bool, i32)>) {
    if let Some((applicable, state)) = object {
        if *applicable {
            *state = 3;
        }
    }
}

/// VA 00766510: id で対象を引き、条件を満たせば 2 フラグを立てる。
pub fn set_active_flags(object: Option<&mut (bool, bool, u8)>, flag: u8) {
    if let Some((slot_ok, active, stored)) = object {
        if *slot_ok {
            *active = true;
            *stored = flag;
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn t_index_table() {
        let mut e = [None; 73];
        e[0] = Some(1);
        e[1] = Some(0);
        e[2] = Some(3);
        let (t, c) = build_index_table(&e);
        assert_eq!(c, 2);
        assert_eq!(t[0], 0);
        assert_eq!(t[1], 73);
        assert_eq!(t[2], 1);
    }

    fn t_release_indexed() {
        let mut table = [73i32; 73];
        table[5] = 2;
        let mut arr = [None, None, Some(9usize)];
        let mut rel = Vec::new();
        release_indexed(&table, &mut arr, true, 5, |v| rel.push(v));
        assert_eq!(rel, vec![9]);
        assert_eq!(arr[2], None);
    }
}
