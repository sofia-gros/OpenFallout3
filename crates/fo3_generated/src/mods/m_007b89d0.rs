pub fn g007b89d0_fn_1(env: &mut Env, mut index: i8, offset: i8) -> i8 {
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

pub fn g007b89d0_fn_0(env: &mut Env, mut flags: i32, index: i8) -> i32 {
    let mut k: i32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return flags;
    __pc = 0;
    }
    2 => {
    let __t3 = k;
    k = ((__t3) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((k as i32) <= (env.g::<i32>(40) as i32)) { 5 } else { 1 };
    }
    4 => {
    let __t1 = ((flags as i32) | (((1 as i32) << ((g007b89d0_fn_1(env, index, (k as i8))) as u32)) as i32));
    flags = __t1;
    __pc = 2;
    }
    5 => {
    let __t2 = ((flags as i32) | (((1 as i32) << ((g007b89d0_fn_1(env, index, ((-k) as i8))) as u32)) as i32));
    flags = __t2;
    __pc = 4;
    }
    6 => {
    k = 1;
    __pc = 3;
    }
    7 => {
    let __t4 = ((flags as i32) | (((1 as i32) << ((index) as u32)) as i32));
    flags = __t4;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
