pub fn g00db0a10_fn_0(env: &mut Env, key: i32, mask: u32, flag: i32) -> () {
    let mut p: u32 = 0;
    let mut s: i32 = 0;
    let mut u: u32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut z: i32 = 0;
    let mut bit: u32 = 0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(p) as u32) + (bit as u32));
    env.set_fix::<u32>(p, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (!(((env.fix::<u32>(p) as u32) & (((bit as u32) * (2 as u32)) as u32)) != 0)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = ((1 as u32) << ((((2 as i32) * (((((x as i32) + (((2 as i32) * (y as i32)) as i32)) as i32) + (8 as i32)) as i32))) as u32));
    bit = __t2;
    __pc = 2;
    }
    4 => {
    __pc = if ((flag as i32) != (2 as i32)) { 3 } else { 0 };
    }
    5 => {
    let __t3 = ((env.fix::<u32>(p) as u32) + (bit as u32));
    env.set_fix::<u32>(p, __t3);
    __pc = 4;
    }
    6 => {
    __pc = if (!(((env.fix::<u32>(p) as u32) & (((bit as u32) * (2 as u32)) as u32)) != 0)) { 5 } else { 4 };
    }
    7 => {
    let __t4 = ((1 as u32) << ((((2 as i32) * (((((x as i32) + (((2 as i32) * (z as i32)) as i32)) as i32) + (4 as i32)) as i32))) as u32));
    bit = __t4;
    __pc = 6;
    }
    8 => {
    __pc = if ((flag as i32) != (1 as i32)) { 7 } else { 4 };
    }
    9 => {
    let __t5 = ((env.fix::<u32>(p) as u32) + (bit as u32));
    env.set_fix::<u32>(p, __t5);
    __pc = 8;
    }
    10 => {
    __pc = if (!(((env.fix::<u32>(p) as u32) & (((bit as u32) * (2 as u32)) as u32)) != 0)) { 9 } else { 8 };
    }
    11 => {
    let __t6 = ((1 as u32) << ((((2 as i32) * (((y as i32) + (((2 as i32) * (z as i32)) as i32)) as i32))) as u32));
    bit = __t6;
    __pc = 10;
    }
    12 => {
    __pc = if ((flag as i32) != (0 as i32)) { 11 } else { 8 };
    }
    13 => {
    __pc = 12;
    }
    14 => {
    z = ((((!((u as u32) >> ((2) as u32))) as u32) & (1 as u32)) as i32);
    __pc = 13;
    }
    15 => {
    y = ((((!((u as u32) >> ((1) as u32))) as u32) & (1 as u32)) as i32);
    __pc = 14;
    }
    16 => {
    x = ((((!u) as u32) & (1 as u32)) as i32);
    __pc = 15;
    }
    17 => {
    u = (s as u32);
    __pc = 16;
    }
    18 => {
    s = ((key as i32) >> ((4) as u32));
    __pc = 17;
    }
    19 => {
    p = env.fix::<u32>(mask + 0);
    __pc = 18;
    }
    _ => { break; }
    }
    }
}
