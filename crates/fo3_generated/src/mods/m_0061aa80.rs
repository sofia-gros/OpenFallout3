pub fn g0061aa80_fn_0(env: &mut Env, enabled: u8, x: f32, y: f32, value: u32) -> () {
    let mut s: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u32>(s + 1208, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = enabled;
    env.set_fix::<u8>(s + 1204, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = y;
    env.set_fix::<f32>(s + 1200, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = x;
    env.set_fix::<f32>(s + 1196, __t4);
    __pc = 3;
    }
    5 => {
    s = (env.gptr(1) as u32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
