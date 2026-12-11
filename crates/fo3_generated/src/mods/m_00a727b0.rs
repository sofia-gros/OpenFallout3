pub fn g00a727b0_m_FUN_00a727b0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u16>((env.ptr_add((this_ as u32), (38 as i64)) as u32)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
