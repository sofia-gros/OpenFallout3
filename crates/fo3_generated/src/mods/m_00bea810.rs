pub fn g00bea810_m_FUN_00bea810_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 12) != PTR_NULL) { env.fix::<f32>(env.fix::<u32>(this_ + 12) + 8) } else { 0.0f32 });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
