pub fn g00be8170_m_FUN_00be8170_0(env: &mut Env, this_: u32, a: i32) -> i32 {
    let mut self_: u32 = 0;
    let mut __pc: u32 = 6;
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
    return env.fix::<i32>(self_ + 6956);
    __pc = 1;
    }
    3 => {
    return env.fix::<i32>(self_ + 6952);
    __pc = 2;
    }
    4 => {
    return env.fix::<i32>(self_ + 6948);
    __pc = 3;
    }
    5 => {
    let __sw: i64 = ((a as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 4 } else if __sw == ((2 as i64) as i64) { 3 } else if __sw == ((3 as i64) as i64) { 2 } else { 1 };
    }
    6 => {
    self_ = (this_ as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
