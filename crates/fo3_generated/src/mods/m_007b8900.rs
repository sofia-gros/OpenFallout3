pub fn g007b8900_fn_2(env: &mut Env, mut index: i8, offset: i8) -> i8 {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return index;
    __pc = 0;
    }
    2 => {
    let __t1 = (((index as i32) - (env.g::<i32>(36) as i32)) as i8);
    index = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((index as i32) >= (env.g::<i32>(36) as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = (((index as i32) + (env.g::<i32>(36) as i32)) as i8);
    index = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((index as i32) < (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    let __t3 = ((index as i8) + (offset as i8));
    index = __t3;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g007b8900_fn_1(env: &mut Env, mask: u32, index: i8) -> i8 {
    let mut k: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    let __t1 = k;
    k = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((k as i32) <= (env.g::<i32>(40) as i32)) { 7 } else { 1 };
    }
    4 => {
    return (1 as i8);
    __pc = 2;
    }
    5 => {
    __pc = if (((mask as u32) & (((1 as i32) << ((g007b8900_fn_2(env, index, (k as i8))) as u32)) as u32)) != 0) { 4 } else { 2 };
    }
    6 => {
    return (1 as i8);
    __pc = 5;
    }
    7 => {
    __pc = if (((mask as u32) & (((1 as i32) << ((g007b8900_fn_2(env, index, ((-k) as i8))) as u32)) as u32)) != 0) { 6 } else { 5 };
    }
    8 => {
    k = 1;
    __pc = 3;
    }
    9 => {
    return (1 as i8);
    __pc = 8;
    }
    10 => {
    __pc = if (((mask as u32) & (((1 as i32) << ((index) as u32)) as u32)) != 0) { 9 } else { 8 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g007b8900_fn_0(env: &mut Env, obj: u32, dir: i8) -> i8 {
    let mut half: i32 = 0;
    let mut i: i32 = 0;
    let mut a: i8 = 0;
    let mut b: i8 = 0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((-1) as i8);
    __pc = 0;
    }
    2 => {
    let __t5 = i;
    i = ((__t5) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (half as i32)) { 17 } else { 1 };
    }
    4 => {
    return b;
    __pc = 2;
    }
    5 => {
    __pc = if (!(g007b8900_fn_1(env, (obj as u32), b) != 0)) { 4 } else { 2 };
    }
    6 => {
    let __t1 = (((b as i32) - (env.g::<i32>(36) as i32)) as i8);
    b = __t1;
    __pc = 5;
    }
    7 => {
    __pc = if ((b as i32) >= (env.g::<i32>(36) as i32)) { 6 } else { 5 };
    }
    8 => {
    let __t2 = (((b as i32) + (env.g::<i32>(36) as i32)) as i8);
    b = __t2;
    __pc = 7;
    }
    9 => {
    __pc = if ((b as i32) < (0 as i32)) { 8 } else { 7 };
    }
    10 => {
    b = (((dir as i32) - (i as i32)) as i8);
    __pc = 9;
    }
    11 => {
    return a;
    __pc = 10;
    }
    12 => {
    __pc = if (!(g007b8900_fn_1(env, (obj as u32), a) != 0)) { 11 } else { 10 };
    }
    13 => {
    let __t3 = (((a as i32) - (env.g::<i32>(36) as i32)) as i8);
    a = __t3;
    __pc = 12;
    }
    14 => {
    __pc = if ((a as i32) >= (env.g::<i32>(36) as i32)) { 13 } else { 12 };
    }
    15 => {
    let __t4 = (((a as i32) + (env.g::<i32>(36) as i32)) as i8);
    a = __t4;
    __pc = 14;
    }
    16 => {
    __pc = if ((a as i32) < (0 as i32)) { 15 } else { 14 };
    }
    17 => {
    a = (((dir as i32) + (i as i32)) as i8);
    __pc = 16;
    }
    18 => {
    i = 0;
    __pc = 3;
    }
    19 => {
    half = ((env.g::<i32>(36) as i32) / (2 as i32));
    __pc = 18;
    }
    _ => { break; }
    }
    }
    return 0;
}
