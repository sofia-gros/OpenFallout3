pub fn g00e01150_m_GetTableValue_0(env: &mut Env, this_: u32, col: i32, row: i32) -> f32 {
    let mut v: u16 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_mul(((v as f32) as f64), (env.fix::<f32>(this_ + 116) as f64)), (env.fix::<f32>(this_ + 112) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    v = env.fix::<u16>(env.fix::<u32>(this_ + 96) + ((((((env.fix::<i32>(this_ + 16) as i32) * (row as i32)) as i32) + (col as i32)) as u32) * 2));
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
