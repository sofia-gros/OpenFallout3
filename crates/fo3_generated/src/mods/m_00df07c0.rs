pub fn g00df07c0_fn_0(env: &mut Env, pucLockedAxes: u32, pkMotion: u32) -> () {
    let mut motion: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (3 as i32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (((((env.fix::<u8>(pucLockedAxes) as i32) >> ((((i as i32) * (2 as i32))) as u32)) as i32) & (3 as i32)) != 0) { 4 } else { 1 };
    }
    6 => {
    i = 0;
    __pc = 2;
    }
    7 => {
    motion = env.fix::<u32>(pkMotion + 0);
    __pc = 6;
    }
    8 => {
    __pc = if (env.fix::<u8>(pucLockedAxes) != 0) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}
