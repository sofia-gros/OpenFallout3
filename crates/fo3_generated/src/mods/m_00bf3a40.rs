pub fn g00bf3a40_fn_0(env: &mut Env, character: i32) -> i32 {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 4;
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if ((character as i32) > (32 as i32)) { 2 } else { 1 };
    }
    4 => {
    return 16;
    __pc = 3;
    }
    5 => {
    return 8;
    __pc = 4;
    }
    6 => {
    return 2;
    __pc = 5;
    }
    7 => {
    return 1;
    __pc = 6;
    }
    8 => {
    return 32;
    __pc = 7;
    }
    9 => {
    let __sw: i64 = ((character as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 8 } else if __sw == ((60 as i64) as i64) { 7 } else if __sw == ((123 as i64) as i64) { 7 } else if __sw == ((62 as i64) as i64) { 6 } else if __sw == ((125 as i64) as i64) { 6 } else if __sw == ((34 as i64) as i64) { 5 } else if __sw == ((39 as i64) as i64) { 5 } else if __sw == ((61 as i64) as i64) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
