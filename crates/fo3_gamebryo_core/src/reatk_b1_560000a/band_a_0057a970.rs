// Band A models: smallest seven functions of the <=250-line band.
// Hex addresses in comments are evidence anchors, not identifiers.

// 0x0057a970: fetch four entries from two indexed tables into a result block.
// offset = 0x38 + which*4 (element size 4 bytes); index = cell + offset.
pub fn fetch_table_entries(
    result: &mut [i32; 4],
    first_table: Option<&[i32]>,
    second_table: Option<&[i32]>,
    which: i32,
    first_index_cell: i32,
    second_index_cell: i32,
) {
    let table_one = match first_table {
        None => return,
        Some(t) => t,
    };
    let offset = 0x38 + which * 4;
    result[0] = table_one[(first_index_cell + offset) as usize];
    result[1] = table_one[(second_index_cell + offset) as usize];
    match second_table {
        Some(table_two) => {
            result[2] = table_two[(first_index_cell + offset) as usize];
            result[3] = table_two[(second_index_cell + offset) as usize];
        }
        None => {
            result[3] = 0;
            result[2] = 0;
        }
    }
}
