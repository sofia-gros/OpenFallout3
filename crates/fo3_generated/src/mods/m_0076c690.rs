pub fn g0076c690_m_FUN_0076c690_0(env: &mut Env, this_: u32, i: i32) -> f32 {
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>((this_ + 944) + ((i as u32) * 4));
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(this_ + 940);
    r = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((i as i32) != (16 as i32)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
