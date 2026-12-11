pub fn g004e9080_m_FUN_004e9080_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 92) != PTR_NULL) { env.fix::<f32>(env.fix::<u32>(this_ + 92) + 8) } else { env.g::<f32>(31) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
