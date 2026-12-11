pub fn g00c49700_m_FUN_00aa7f70_0(env: &mut Env, this_: u32) -> () {
    let mut original: i32 = 0;
    let mut removed: i32 = 0;
    let mut i: i32 = 0;
    let mut source: u32 = 0;
    let mut next: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t6 = i;
    i = ((__t6) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 40) as i32)) { 10 } else { 0 };
    }
    3 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 1;
    }
    4 => {
    let __t2 = env.fix::<i32>(next);
    env.set_fix::<i32>((env.fix::<u32>(this_ + 24) + ((((i as i32) + (1 as i32)) as u32) * 16)) + 0, __t2);
    __pc = 3;
    }
    5 => {
    next = ((env.fix::<u32>(this_ + 24) + ((((((i as i32) + (original as i32)) as i32) + (1 as i32)) as u32) * 16)) + 0);
    __pc = 4;
    }
    6 => {
    __pc = if (((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((i as u32) * 16)) + 0) as i32) == (7 as i32)) || ((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((i as u32) * 16)) + 0) as i32) == (8 as i32))) { 5 } else { 1 };
    }
    7 => {
    let __t3 = env.fix::<i32>(source);
    env.set_fix::<i32>((env.fix::<u32>(this_ + 24) + ((i as u32) * 16)) + 0, __t3);
    __pc = 6;
    }
    8 => {
    source = ((env.fix::<u32>(this_ + 24) + ((((i as i32) + (original as i32)) as u32) * 16)) + 0);
    __pc = 7;
    }
    9 => {
    __pc = if ((((i as i32) + (original as i32)) as i32) < (removed as i32)) { 8 } else { 1 };
    }
    10 => {
    __pc = if (((((i as i32) < (env.fix::<i32>(this_ + 40) as i32)) && ((env.fix::<i32>(this_ + 40) as i32) > (0 as i32))) && (((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((((i as i32) + (original as i32)) as u32) * 16)) + 0) as i32) == (4 as i32)) || ((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((((i as i32) + (original as i32)) as u32) * 16)) + 0) as i32) == (5 as i32)))) && ((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((((((i as i32) + (original as i32)) as i32) + (1 as i32)) as u32) * 16)) + 0) as i32) == (6 as i32))) { 12 } else { 9 };
    }
    11 => {
    let __t4 = ((env.fix::<i32>(this_ + 40) as i32) - (2 as i32));
    env.set_fix::<i32>(this_ + 40, __t4);
    __pc = 10;
    }
    12 => {
    let __t5 = ((original as i32) + (2 as i32));
    original = __t5;
    __pc = 11;
    }
    13 => {
    i = 0;
    __pc = 2;
    }
    14 => {
    removed = env.fix::<i32>(this_ + 40);
    __pc = 13;
    }
    15 => {
    original = 0;
    __pc = 14;
    }
    _ => { break; }
    }
    }
}
