pub fn g00df0810_fn_0(env: &mut Env, index: i32, channel: i32, sources: u32, dests: u32) -> () {
    let mut source: u32 = 0;
    let mut dest: u32 = 0;
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(((dest + 16) + ((channel as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(((source + 4) + ((channel as u32) * 20)) + 0);
    value = __t2;
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(((source + 4) + ((channel as u32) * 20)) + 4);
    value = __t3;
    __pc = 1;
    }
    4 => {
    __pc = if ((((((env.fix::<u8>(source + 0) as i32) >> ((((channel as i32) * (2 as i32))) as u32)) as i32) & (3 as i32)) as i32) == (1 as i32)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    dest = (dests + ((index as u32) * 32));
    __pc = 5;
    }
    7 => {
    source = (sources + ((index as u32) * 64));
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
