pub fn g00ba14b0_m_FUN_00bb3070_1(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 28;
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
    __pc = if ((i as i32) < (env.fix::<u16>(this_ + 40) as i32)) { 26 } else { 0 };
    }
    3 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 64, __t1);
    __pc = 1;
    }
    4 => {
    let _ = ();
    __pc = 3;
    }
    5 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 56, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 52, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 32, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 28, __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 48, __t6);
    __pc = 8;
    }
    10 => {
    let __t7 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 44, __t7);
    __pc = 9;
    }
    11 => {
    let __t8 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 40, __t8);
    __pc = 10;
    }
    12 => {
    let __t9 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 36, __t9);
    __pc = 11;
    }
    13 => {
    let __t10 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 24, __t10);
    __pc = 12;
    }
    14 => {
    let __t11 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 20, __t11);
    __pc = 13;
    }
    15 => {
    let __t12 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 16, __t12);
    __pc = 14;
    }
    16 => {
    let _ = ();
    __pc = 15;
    }
    17 => {
    let _ = ();
    __pc = 16;
    }
    18 => {
    let _ = ();
    __pc = 17;
    }
    19 => {
    let _ = ();
    __pc = 18;
    }
    20 => {
    let _ = ();
    __pc = 19;
    }
    21 => {
    let _ = ();
    __pc = 20;
    }
    22 => {
    let _ = ();
    __pc = 21;
    }
    23 => {
    let _ = ();
    __pc = 22;
    }
    24 => {
    let _ = ();
    __pc = 23;
    }
    25 => {
    let _ = ();
    __pc = 24;
    }
    26 => {
    let _ = ();
    __pc = 25;
    }
    27 => {
    i = 0;
    __pc = 2;
    }
    28 => {
    __pc = if ((env.fix::<u32>(this_ + 44) != PTR_NULL) && (env.fix::<u16>(this_ + 40) != 0)) { 27 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00ba14b0_m_FUN_00ba14b0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(this_ + 8) != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
