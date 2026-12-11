pub fn g00bb4600_m_FUN_00bb4600_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((if (env.fix::<u32>(this_ + 4) == 0) { 0 } else { (((env.ptr_key(env.fix::<u32>(this_ + 8)) - env.ptr_key(env.fix::<u32>(this_ + 4))) / 56) as i32) }) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
