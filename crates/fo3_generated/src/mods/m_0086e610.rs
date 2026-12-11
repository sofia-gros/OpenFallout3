pub fn g0086e610_fn_0(env: &mut Env, sel: i32, out: u32, fl: u32) -> bool {
    let mut __pc: u32 = 24;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    let __t1 = ((env.fix::<u32>(fl) as u32) | (32 as u32));
    env.set_fix::<u32>(fl, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = 2;
    env.set_fix::<i32>(out, __t2);
    __pc = 3;
    }
    5 => {
    return true;
    __pc = 4;
    }
    6 => {
    let __t3 = ((env.fix::<u32>(fl) as u32) | (128 as u32));
    env.set_fix::<u32>(fl, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = 2;
    env.set_fix::<i32>(out, __t4);
    __pc = 6;
    }
    8 => {
    return true;
    __pc = 7;
    }
    9 => {
    let __t5 = ((env.fix::<u32>(fl) as u32) | (64 as u32));
    env.set_fix::<u32>(fl, __t5);
    __pc = 8;
    }
    10 => {
    let __t6 = 2;
    env.set_fix::<i32>(out, __t6);
    __pc = 9;
    }
    11 => {
    return true;
    __pc = 10;
    }
    12 => {
    let __t7 = ((env.fix::<u32>(fl) as u32) | (32 as u32));
    env.set_fix::<u32>(fl, __t7);
    __pc = 11;
    }
    13 => {
    let __t8 = 1;
    env.set_fix::<i32>(out, __t8);
    __pc = 12;
    }
    14 => {
    return true;
    __pc = 13;
    }
    15 => {
    let __t9 = ((env.fix::<u32>(fl) as u32) | (128 as u32));
    env.set_fix::<u32>(fl, __t9);
    __pc = 14;
    }
    16 => {
    let __t10 = 1;
    env.set_fix::<i32>(out, __t10);
    __pc = 15;
    }
    17 => {
    return true;
    __pc = 16;
    }
    18 => {
    let __t11 = ((env.fix::<u32>(fl) as u32) | (64 as u32));
    env.set_fix::<u32>(fl, __t11);
    __pc = 17;
    }
    19 => {
    let __t12 = 1;
    env.set_fix::<i32>(out, __t12);
    __pc = 18;
    }
    20 => {
    return true;
    __pc = 19;
    }
    21 => {
    let __t13 = ((env.fix::<u32>(fl) as u32) | (80 as u32));
    env.set_fix::<u32>(fl, __t13);
    __pc = 20;
    }
    22 => {
    let __t14 = 1;
    env.set_fix::<i32>(out, __t14);
    __pc = 21;
    }
    23 => {
    let __sw: i64 = ((sel as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 22 } else if __sw == ((1 as i64) as i64) { 19 } else if __sw == ((2 as i64) as i64) { 16 } else if __sw == ((3 as i64) as i64) { 13 } else if __sw == ((5 as i64) as i64) { 10 } else if __sw == ((6 as i64) as i64) { 7 } else if __sw == ((4 as i64) as i64) { 4 } else { 1 };
    }
    24 => {
    let __t15 = ((env.fix::<u32>(fl) as u32) & (268435440 as u32));
    env.set_fix::<u32>(fl, __t15);
    __pc = 23;
    }
    _ => { break; }
    }
    }
    return false;
}
