pub fn g0050ea20_m_FUN_0050ea20_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((env.fix::<u32>(this_ + 16) != PTR_NULL) && (((env.fix::<u8>(env.fix::<u32>(this_ + 16) + 195) as i32) & (4 as i32)) != 0)) && ((env.fix::<f32>(this_ + 244) as f64) > ((((0.0f64 as f64) + (((((env.g::<f64>(127) as f64) - (0.0f64 as f64)) as f64) * (((env.fix::<u8>(env.fix::<u32>(this_ + 16) + 190) as f64) * (env.g::<f64>(126) as f64)) as f64)) as f64)) as f32) as f64))) || (((env.fix::<u32>(this_ + 20) != PTR_NULL) && (((env.fix::<u8>(env.fix::<u32>(this_ + 20) + 195) as i32) & (4 as i32)) != 0)) && ((env.fix::<f32>(this_ + 244) as f64) < ((((((((env.fix::<u8>(env.fix::<u32>(this_ + 20) + 191) as f64) * (env.g::<f64>(126) as f64)) as f64) * (env.g::<f64>(128) as f64)) as f64) + (env.g::<f64>(129) as f64)) as f32) as f64))))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
