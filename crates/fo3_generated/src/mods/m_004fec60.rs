pub fn g004fec60_m_FUN_004fec60_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 104) != PTR_NULL) { env.fix::<u32>(this_ + 104) } else { (env.obj_base(22, 0) as u32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
