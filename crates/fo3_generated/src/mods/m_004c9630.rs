pub fn g004c9630_m_FUN_004c9630_0(env: &mut Env, this_: u32, a: u8, b: u16, c: u16, val: f32) -> () {
    let mut t: u32 = 0;
    let mut row: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = val;
    env.set_fix::<f32>((env.fix::<u32>(env.fix::<u32>((t + 64) + ((a as u32) * 4)) + ((b as u32) * 4)) + ((c as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>((env.fix::<u32>(env.fix::<u32>(row) + ((b as u32) * 4)) + ((c as u32) * 4)), __t2);
    __pc = 0;
    }
    3 => {
    row = ((t + 64) + ((a as u32) * 4));
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>((t + 64) + ((a as u32) * 4)) != PTR_NULL) { 3 } else { 0 };
    }
    5 => {
    __pc = if ((val as f64) > (0.0f32 as f64)) { 1 } else { 4 };
    }
    6 => {
    __pc = if (t != PTR_NULL) { 5 } else { 0 };
    }
    7 => {
    t = env.fix::<u32>(this_ + 40);
    __pc = 6;
    }
    8 => {
    __pc = if ((((a as i32) < (4 as i32)) && ((b as i32) < (289 as i32))) && ((c as i32) < (6 as i32))) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}
