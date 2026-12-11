pub fn g00bb8140_m_SetDepthParams_0(env: &mut Env, this_: u32, afDepth: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 163840.0f32;
    env.set_fix::<f32>((env.ptr_add((this_ as u32), (48 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((((1.0f64 as f64) - (((afDepth as f64) * (env.g::<f64>(7) as f64)) as f64)) as f64) * (env.g::<f64>(8) as f64)) as f32);
    env.set_fix::<f32>((env.ptr_add((this_ as u32), (44 as i64)) as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
