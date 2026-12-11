pub fn g0098c1e0_m_OffsetEntries_0(env: &mut Env, this_: u32, offset: f32) -> () {
    let mut track: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(track + 52) as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (env.x87_add((env.fix::<f32>((env.fix::<u32>(track + 48) + ((i as u32) * 112)) + 0) as f64), (offset as f64)) as f32);
    env.set_fix::<f32>((env.fix::<u32>(track + 48) + ((i as u32) * 112)) + 0, __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    track = env.fix::<u32>(env.fix::<u32>(this_ + 12) + 8);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
