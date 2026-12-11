pub fn g00568660_m_FUN_00568660_0(env: &mut Env, this_: u32) -> i32 {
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
    return env.fix::<i32>(this_ + 8);
    __pc = 1;
    }
    3 => {
    __pc = if (this_ != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
