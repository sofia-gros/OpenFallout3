pub fn g0061b9b0_fn_0(env: &mut Env) -> f32 {
    let mut result: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    result = (if (env.gptr(169) != PTR_NULL) { env.fix::<f32>(env.gptr(169) + 180) } else { 1.0f32 });
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
