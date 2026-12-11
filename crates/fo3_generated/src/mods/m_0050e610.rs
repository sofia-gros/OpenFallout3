pub fn g0050e610_fn_0(env: &mut Env, record: u32, mode: i32) -> bool {
    let mut accepted: bool = false;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return accepted;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = true;
    accepted = __t1;
    __pc = 2;
    }
    4 => {
    let __sw: i64 = ((env.fix::<u32>(record + 4) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 3 } else if __sw == ((1 as i64) as i64) { 3 } else if __sw == ((2 as i64) as i64) { 3 } else if __sw == ((3 as i64) as i64) { 3 } else if __sw == ((9 as i64) as i64) { 3 } else if __sw == ((10 as i64) as i64) { 3 } else { 1 };
    }
    5 => {
    __pc = if ((mode as i32) == (1 as i32)) { 4 } else { 1 };
    }
    6 => {
    accepted = false;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
