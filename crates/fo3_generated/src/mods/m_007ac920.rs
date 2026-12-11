pub fn g007ac920_m_FUN_007ac920_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.x87_sub((env.fix::<f32>(env.fix::<u32>(this_ + 188) + 28) as f64), (env.fix::<f32>(env.fix::<u32>(this_ + 188) + 24) as f64)) as f64) * (0.75f64 as f64)) as f64) + (env.fix::<f32>(env.fix::<u32>(this_ + 188) + 24) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    return (env.x87_add((env.fix::<f32>(env.fix::<u32>(this_ + 188) + 28) as f64), (env.g::<f32>(122) as f64)) as f32);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u8>(env.fix::<u32>(this_ + 188) + 1) != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
