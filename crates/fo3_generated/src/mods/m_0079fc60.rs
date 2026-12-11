pub fn g0079fc60_m_FUN_0079fc60_0(env: &mut Env, this_: u32, i: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((env.fix::<u32>(this_ + 28) + ((i as u32) * 20)) + 4);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
