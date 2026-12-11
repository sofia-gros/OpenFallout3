pub fn g00c1a640_m_FUN_00c1a640_0(env: &mut Env, this_: u32, a: u16) -> u16 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a;
    env.set_fix::<u16>(((env.ptr_add((this_ as u32), (196 as i64)) as u32) + ((0 as u32) * 2)), __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
