pub fn g004c95d0_m_FUN_004c95d0_0(env: &mut Env, this_: u32, group: u8, slot: u16, index: u16) -> f32 {
    let mut total: f32 = 0.0;
    let mut w: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return total;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>((w + 0) + ((index as u32) * 4));
    total = __t1;
    __pc = 1;
    }
    3 => {
    w = env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((group as u32) * 4)) + ((slot as u32) * 4));
    __pc = 2;
    }
    4 => {
    __pc = if ((((((group as i32) < (4 as i32)) && ((slot as i32) < (289 as i32))) && ((index as i32) < (6 as i32))) && (env.fix::<u32>(this_ + 40) != PTR_NULL)) && (env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((group as u32) * 4)) != PTR_NULL)) { 3 } else { 1 };
    }
    5 => {
    total = 0.0f32;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
