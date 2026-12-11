pub fn g005bd040_fn_0(env: &mut Env, first: i32, second: u16, otherFirst: i32, otherSecond: u16) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (((first as i32) == (otherFirst as i32)) && ((second as u16) == (otherSecond as u16))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
