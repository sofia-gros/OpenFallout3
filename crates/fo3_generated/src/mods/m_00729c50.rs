pub fn g00729c50_m_FUN_00729c50_0(env: &mut Env, this_: u32) -> f32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = env.g::<f32>(80);
    value = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((value as f64) == (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = env.fix::<f32>(env.fix::<u32>(this_ + 28) + 308);
    value = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = env.g::<f32>(80);
    value = __t3;
    __pc = 1;
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 28) != PTR_NULL) { 4 } else { 5 };
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
