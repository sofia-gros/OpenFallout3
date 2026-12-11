pub fn g007b8880_fn_1(env: &mut Env, mut index: i8, offset: i8) -> i8 {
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

pub fn g007b8880_fn_0(env: &mut Env, mask: u32, index: i8) -> i8 {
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
    __pc = if (((mask as u32) & (((1 as i32) << ((g007b8880_fn_1(env, index, (k as i8))) as u32)) as u32)) != 0) { 4 } else { 2 };
    }
    6 => {
    return (1 as i8);
    __pc = 5;
    }
    7 => {
    __pc = if (((mask as u32) & (((1 as i32) << ((g007b8880_fn_1(env, index, ((-k) as i8))) as u32)) as u32)) != 0) { 6 } else { 5 };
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
