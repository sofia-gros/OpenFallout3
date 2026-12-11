pub fn g00501720_m_FUN_00501720_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 192) != PTR_NULL) { env.fix::<u32>(this_ + 192) } else { env.obj_base(12, 0) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
