pub fn g005a19b0_fn_0(env: &mut Env, a1: i32) -> bool {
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
    let __sw: i64 = ((a1 as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 2 } else if __sw == ((1 as i64) as i64) { 2 } else if __sw == ((2 as i64) as i64) { 2 } else if __sw == ((3 as i64) as i64) { 2 } else if __sw == ((4 as i64) as i64) { 2 } else if __sw == ((5 as i64) as i64) { 2 } else if __sw == ((6 as i64) as i64) { 2 } else if __sw == ((7 as i64) as i64) { 2 } else if __sw == ((8 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
