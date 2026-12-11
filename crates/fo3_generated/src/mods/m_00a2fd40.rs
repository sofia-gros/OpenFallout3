pub fn g00a2fd40_m_FUN_00a2fd40_0(env: &mut Env, this_: u32, usIndex: u16) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(env.ptr_add((env.fix::<u32>(env.fix::<u32>(this_ + 56) + ((usIndex as u32) * 4)) as u32), (((2 as i64)) * 4)));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
