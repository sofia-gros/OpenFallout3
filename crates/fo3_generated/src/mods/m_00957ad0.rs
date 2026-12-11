pub fn g00957ad0_fn_0(env: &mut Env, t: u32, flag: u8) -> () {
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    let mut w: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (n as i32)) { 6 } else { 0 };
    }
    3 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(it + 4, __t1);
    __pc = 1;
    }
    4 => {
    __pc = if (((env.fix::<i16>(w + ((i as u32) * 2)) as i32) > (0 as i32)) || ((flag as i32) == (0 as i32))) { 3 } else { 1 };
    }
    5 => {
    it = env.fix::<u32>(env.fix::<u32>(t + 12) + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    w = env.fix::<u32>(t + 4);
    __pc = 5;
    }
    7 => {
    i = 0;
    __pc = 2;
    }
    8 => {
    n = env.fix::<i32>(t + 16);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
