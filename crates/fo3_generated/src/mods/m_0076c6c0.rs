pub fn g0076c6c0_m_FUN_0076c6c0_0(env: &mut Env, this_: u32, index: i32) -> f32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 2;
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
    value = env.fix::<f32>((env.ptr_add(env.ptr_add((this_ as u32), (648 as i64)), (((index as i32) * (4 as i32)) as i64)) as u32));
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
