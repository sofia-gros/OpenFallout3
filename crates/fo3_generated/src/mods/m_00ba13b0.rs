pub fn g00ba13b0_m_UpdateScaledValue_0(env: &mut Env, this_: u32, unused: i32) -> bool {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = (((((env.g::<f32>(32) as f64) / (env.g::<f64>(33) as f64)) as f64) * (env.g::<f32>(34) as f64)) as f32);
    env.set_fix::<f32>((env.ptr_add((this_ as u32), (176 as i64)) as u32), __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
