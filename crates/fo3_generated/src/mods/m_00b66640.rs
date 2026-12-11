pub fn g00b66640_m_FUN_00b66640_0(env: &mut Env, this_: u32, a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8, i: u8, j: u8) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((8 as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = h;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((7 as u32) * 1)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = g;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((6 as u32) * 1)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = f;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((5 as u32) * 1)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = e;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((4 as u32) * 1)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = d;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((3 as u32) * 1)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = c;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((2 as u32) * 1)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = b;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((1 as u32) * 1)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = a;
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((0 as u32) * 1)), __t9);
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<u16>(this_ + 168) as i32) == (9 as i32)) { 9 } else { 0 };
    }
    _ => { break; }
    }
    }
}
