pub fn g00a49460_m_FUN_00a49460_0(env: &mut Env, this_: u32, channel: u16) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<f32>((env.ptr_add((this_ as u32), (12 as i64)) as u32)) as f64) != (env.g::<f32>(1) as f64)) || ((env.fix::<f32>((env.ptr_add((this_ as u32), (16 as i64)) as u32)) as f64) != (env.g::<f32>(2) as f64))) || ((env.fix::<f32>((env.ptr_add((this_ as u32), (20 as i64)) as u32)) as f64) != (env.g::<f32>(3) as f64))) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<i32>((env.ptr_add((this_ as u32), (24 as i64)) as u32)) != 0) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
