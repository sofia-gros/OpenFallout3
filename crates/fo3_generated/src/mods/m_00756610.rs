pub fn g00756610_m_FUN_00756610_0(env: &mut Env, this_: u32) -> i32 {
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
    return env.fix::<i32>(env.fix::<u32>(this_ + 280) + 24);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 280) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
