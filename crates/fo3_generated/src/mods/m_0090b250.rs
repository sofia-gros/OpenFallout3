pub fn g0090b250_m_FUN_0090b250_0(env: &mut Env, this_: u32, i: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(env.fix::<u32>(this_ + 160) + ((((i as i32) - (env.fix::<u16>(this_ + 156) as i32)) as u32) * 4));
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>((env.fix::<u32>(this_ + 152) + ((i as u32) * 48)) + 0);
    __pc = 1;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<u16>(this_ + 156) as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
