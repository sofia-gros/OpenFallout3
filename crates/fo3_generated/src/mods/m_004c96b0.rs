pub fn g004c96b0_m_FUN_004c96b0_0(env: &mut Env, this_: u32, group: u8, index: u16) -> () {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t5 = j;
    j = ((__t5) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((j as i32) < (289 as i32)) { 7 } else { 0 };
    }
    3 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>((env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((group as u32) * 4)) + ((j as u32) * 4)) + ((5 as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as i32) < (5 as i32)) { 6 } else { 3 };
    }
    6 => {
    let __t2 = env.fix::<f32>(env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((group as u32) * 4)) + ((j as u32) * 4)) + ((((i as i32) + (1 as i32)) as u32) * 4));
    env.set_fix::<f32>((env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((group as u32) * 4)) + ((j as u32) * 4)) + ((i as u32) * 4)), __t2);
    __pc = 4;
    }
    7 => {
    let __t4 = (index as i32);
    i = __t4;
    __pc = 5;
    }
    8 => {
    j = 0;
    __pc = 2;
    }
    9 => {
    __pc = if (env.fix::<u32>((env.fix::<u32>(this_ + 40) + 64) + ((group as u32) * 4)) != PTR_NULL) { 8 } else { 0 };
    }
    10 => {
    let __t6 = 0;
    env.set_fix::<i32>((env.fix::<u32>((env.fix::<u32>(this_ + 40) + 48) + ((group as u32) * 4)) + ((5 as u32) * 4)), __t6);
    __pc = 9;
    }
    11 => {
    let __t8 = i;
    i = ((__t8) + 1);
    __pc = 12;
    }
    12 => {
    __pc = if ((i as i32) < (5 as i32)) { 13 } else { 10 };
    }
    13 => {
    let __t7 = env.fix::<i32>(env.fix::<u32>((env.fix::<u32>(this_ + 40) + 48) + ((group as u32) * 4)) + ((((i as i32) + (1 as i32)) as u32) * 4));
    env.set_fix::<i32>((env.fix::<u32>((env.fix::<u32>(this_ + 40) + 48) + ((group as u32) * 4)) + ((i as u32) * 4)), __t7);
    __pc = 11;
    }
    14 => {
    let __t9 = (index as i32);
    i = __t9;
    __pc = 12;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    __pc = if ((((group as i32) < (4 as i32)) && ((index as i32) < (6 as i32))) && (env.fix::<u32>(this_ + 40) != PTR_NULL)) { 15 } else { 0 };
    }
    _ => { break; }
    }
    }
}
