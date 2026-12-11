pub fn g00be8090_m_FUN_00be8090_0(env: &mut Env, this_: u32, index: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(env.fix::<u32>((this_ + 0) + ((index as u32) * 4)) + 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
