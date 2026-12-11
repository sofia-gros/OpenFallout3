pub fn g00aa4990_m_FUN_00aa4990_0(env: &mut Env, this_: u32, key: i64) -> i32 {
    let mut group: u8 = 0;
    let mut index: u8 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((index as i32) + (((group as i32) * (4 as i32)) as i32));
    __pc = 0;
    }
    2 => {
    index = (((key as i64) >> ((56) as u32)) as u8);
    __pc = 1;
    }
    3 => {
    group = (((key as i64) >> ((16) as u32)) as u8);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
