pub fn g0050ead0_m_FUN_0050ead0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<u32>(this_ + 16) != PTR_NULL) && (((env.fix::<u8>(env.fix::<u32>(this_ + 16) + 195) as i32) & (8 as i32)) != 0)) && ((env.fix::<f32>(this_ + 244) as f64) > ((((0.0f64 as f64) + (((((env.g::<f64>(127) as f64) - (0.0f64 as f64)) as f64) * (((env.fix::<u8>(env.fix::<u32>(this_ + 16) + 190) as f64) * (env.g::<f64>(126) as f64)) as f64)) as f64)) as f32) as f64))) || (((env.fix::<u32>(this_ + 20) != PTR_NULL) && (((env.fix::<u8>(env.fix::<u32>(this_ + 20) + 195) as i32) & (8 as i32)) != 0)) && ((env.fix::<f32>(this_ + 244) as f64) < ((((((((env.fix::<u8>(env.fix::<u32>(this_ + 20) + 191) as f64) * (env.g::<f64>(126) as f64)) as f64) * (env.g::<f64>(128) as f64)) as f64) + (env.g::<f64>(129) as f64)) as f32) as f64)))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
