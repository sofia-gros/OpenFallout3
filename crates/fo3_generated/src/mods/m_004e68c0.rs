pub fn g004e68c0_fn_0(env: &mut Env, value: i32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    let __sw: i64 = ((value as i64) as i64);
    __pc = if __sw == ((58 as i64) as i64) { 2 } else if __sw == ((59 as i64) as i64) { 2 } else if __sw == ((60 as i64) as i64) { 2 } else if __sw == ((61 as i64) as i64) { 2 } else if __sw == ((62 as i64) as i64) { 2 } else if __sw == ((3 as i64) as i64) { 2 } else if __sw == ((64 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
