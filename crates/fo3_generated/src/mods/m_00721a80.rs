pub fn g00721a80_m_FUN_00721a80_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1.0f32;
    __pc = 0;
    }
    2 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 96) + 680);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(this_ + 96) != PTR_NULL) && (!(env.fix::<i32>(env.fix::<u32>(this_ + 96) + 40) != 0))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
