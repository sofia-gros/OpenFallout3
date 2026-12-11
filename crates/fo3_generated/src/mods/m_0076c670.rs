pub fn g0076c670_m_FUN_0076c670_0(env: &mut Env, this_: u32, index: i32) -> f32 {
    let mut t: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return t;
    __pc = 0;
    }
    2 => {
    t = env.fix::<f32>((this_ as u32) + ((((((356 as i32) / (4 as i32)) as i32) + (index as i32)) as u32) * 4));
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
