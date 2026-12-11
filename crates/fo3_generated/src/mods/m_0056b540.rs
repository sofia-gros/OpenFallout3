pub fn g0056b540_m_FUN_0056b540_0(env: &mut Env, this_: u32, out: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return out;
    __pc = 0;
    }
    2 => {
    let __t1 = (if (env.fix::<u32>(this_ + 8) != PTR_NULL) { env.fix::<bool>(env.fix::<u32>(this_ + 8) + 44) } else { false });
    env.set_fix::<bool>(out, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
