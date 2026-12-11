pub fn g00be7ee0_m_FUN_00be7ee0_0(env: &mut Env, this_: u32, param_1: i32, param_2: i32) -> i32 {
    let mut eax: i32 = 0;
    let mut base: u32 = 0;
    let mut index: i32 = 0;
    let mut __pc: u32 = 27;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = 1;
    }
    4 => {
    return (env.g::<i16>(371) as i32);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.g::<bool>(280) as i32) != (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    return (env.g::<i16>(370) as i32);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.g::<bool>(280) as i32) != (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    __pc = 1;
    }
    10 => {
    return (env.g::<i16>(369) as i32);
    __pc = 9;
    }
    11 => {
    __pc = if ((env.g::<bool>(280) as i32) != (0 as i32)) { 10 } else { 9 };
    }
    12 => {
    __pc = 1;
    }
    13 => {
    return (env.g::<i16>(368) as i32);
    __pc = 12;
    }
    14 => {
    __pc = if ((env.g::<bool>(280) as i32) != (0 as i32)) { 13 } else { 12 };
    }
    15 => {
    return env.fix::<i32>(base + ((5 as u32) * 4));
    __pc = 14;
    }
    16 => {
    return env.fix::<i32>(base + ((4 as u32) * 4));
    __pc = 15;
    }
    17 => {
    return env.fix::<i32>(base + ((3 as u32) * 4));
    __pc = 16;
    }
    18 => {
    return env.fix::<i32>(base + ((2 as u32) * 4));
    __pc = 17;
    }
    19 => {
    return env.fix::<i32>(base + ((1 as u32) * 4));
    __pc = 18;
    }
    20 => {
    return env.fix::<i32>(base + ((0 as u32) * 4));
    __pc = 19;
    }
    21 => {
    let __sw: i64 = ((index as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 20 } else if __sw == ((1 as i64) as i64) { 19 } else if __sw == ((2 as i64) as i64) { 18 } else if __sw == ((3 as i64) as i64) { 17 } else if __sw == ((4 as i64) as i64) { 16 } else if __sw == ((5 as i64) as i64) { 15 } else if __sw == ((6 as i64) as i64) { 14 } else if __sw == ((7 as i64) as i64) { 11 } else if __sw == ((8 as i64) as i64) { 8 } else if __sw == ((9 as i64) as i64) { 5 } else { 2 };
    }
    22 => {
    return 0;
    __pc = 21;
    }
    23 => {
    __pc = if (((index as i32) < (0 as i32)) || ((index as i32) > (9 as i32))) { 22 } else { 21 };
    }
    24 => {
    index = ((param_2 as i32) - (1 as i32));
    __pc = 23;
    }
    25 => {
    base = (env.ptr_add(env.ptr_add((this_ as u32), (52 as i64)), (eax as i64)) as u32);
    __pc = 24;
    }
    26 => {
    let __t1 = ((eax as i32) * (32 as i32));
    eax = __t1;
    __pc = 25;
    }
    27 => {
    eax = ((param_1 as i32) * (5 as i32));
    __pc = 26;
    }
    _ => { break; }
    }
    }
    return 0;
}
