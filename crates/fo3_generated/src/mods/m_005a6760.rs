pub fn g005a6760_m_FUN_005a6760_0(env: &mut Env, this_: u32, other: u32) -> i32 {
    let mut result: i32 = 0;
    let mut a: i8 = 0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = 1;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((a as i32) == ((-1) as i32)) || (((env.fix::<i8>(other + 3) as i32) != ((-1) as i32)) && ((a as i32) >= (env.fix::<i8>(other + 3) as i32)))) { 2 } else { 1 };
    }
    4 => {
    return 0;
    __pc = 3;
    }
    5 => {
    __pc = if ((((a as i32) == ((-1) as i32)) && ((env.fix::<i8>(other + 3) as i32) == ((-1) as i32))) || ((a as i32) == (env.fix::<i8>(other + 3) as i32))) { 4 } else { 3 };
    }
    6 => {
    let __t2 = (env.fix::<i8>(this_ + 59) as i8);
    a = __t2;
    __pc = 5;
    }
    7 => {
    return result;
    __pc = 0;
    }
    8 => {
    let __t3 = 1;
    result = __t3;
    __pc = 7;
    }
    9 => {
    __pc = if (((a as i32) == ((-1) as i32)) || (((env.fix::<i8>(other + 1) as i32) != ((-1) as i32)) && ((a as i32) >= (env.fix::<i8>(other + 1) as i32)))) { 8 } else { 7 };
    }
    10 => {
    __pc = if ((((a as i32) == ((-1) as i32)) && ((env.fix::<i8>(other + 1) as i32) == ((-1) as i32))) || ((a as i32) == (env.fix::<i8>(other + 1) as i32))) { 6 } else { 9 };
    }
    11 => {
    let __t4 = (env.fix::<i8>(this_ + 57) as i8);
    a = __t4;
    __pc = 10;
    }
    12 => {
    return result;
    __pc = 0;
    }
    13 => {
    let __t5 = 1;
    result = __t5;
    __pc = 12;
    }
    14 => {
    __pc = if (((a as i32) == ((-1) as i32)) || (((env.fix::<i8>(other + 2) as i32) != ((-1) as i32)) && ((a as i32) >= (env.fix::<i8>(other + 2) as i32)))) { 13 } else { 12 };
    }
    15 => {
    __pc = if ((((a as i32) == (0 as i32)) && ((env.fix::<i8>(other + 2) as i32) == ((-1) as i32))) || ((a as i32) == (env.fix::<i8>(other + 2) as i32))) { 11 } else { 14 };
    }
    16 => {
    let __t6 = (env.fix::<i8>(this_ + 58) as i8);
    a = __t6;
    __pc = 15;
    }
    17 => {
    return result;
    __pc = 0;
    }
    18 => {
    let __t7 = 1;
    result = __t7;
    __pc = 17;
    }
    19 => {
    __pc = if (((a as i32) == ((-1) as i32)) || (((env.fix::<i8>(other + 0) as i32) != ((-1) as i32)) && ((a as i32) >= (env.fix::<i8>(other + 0) as i32)))) { 18 } else { 17 };
    }
    20 => {
    __pc = if ((((a as i32) == ((-1) as i32)) && ((env.fix::<i8>(other + 0) as i32) == ((-1) as i32))) || ((a as i32) == (env.fix::<i8>(other + 0) as i32))) { 16 } else { 19 };
    }
    21 => {
    let __t8 = (env.fix::<i8>(this_ + 56) as i8);
    a = __t8;
    __pc = 20;
    }
    22 => {
    __pc = 21;
    }
    23 => {
    result = (-1);
    __pc = 22;
    }
    _ => { break; }
    }
    }
    return 0;
}
