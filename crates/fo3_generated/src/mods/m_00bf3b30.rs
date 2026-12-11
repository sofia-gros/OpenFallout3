pub fn g00bf3b30_m_FUN_00bf3b30_0(env: &mut Env, this_: u32, font: i32) -> f32 {
    let mut padding: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return padding;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = 4.0f32;
    padding = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = 2.0f32;
    padding = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = 6.0f32;
    padding = __t3;
    __pc = 6;
    }
    8 => {
    let __sw: i64 = ((font as i64) as i64);
    __pc = if __sw == ((3 as i64) as i64) { 7 } else if __sw == ((7 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 3 } else if __sw == ((6 as i64) as i64) { 3 } else { 1 };
    }
    9 => {
    padding = 0.0f32;
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
