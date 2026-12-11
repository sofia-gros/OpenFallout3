pub fn g00a2a4e0_fn_0(env: &mut Env, list: u32, key1: i32, key2: i32, out: u32) -> u32 {
    let mut ppBlock: u32 = 0;
    let mut pkBlock: u32 = 0;
    let mut entry: u32 = 0;
    let mut end: u32 = 0;
    let mut blocks: u32 = 0;
    let mut __pc: u32 = 26;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 9;
    }
    2 => {
    __pc = 3;
    }
    3 => {
    __pc = if true { 21 } else { 0 };
    }
    4 => {
    let __t1 = ppBlock;
    ppBlock = env.ptr_add(__t1, 4);
    __pc = 2;
    }
    5 => {
    let __t2 = env.ptr_add(env.ptr_add((pkBlock as u32), (env.fix::<i32>(pkBlock + 0) as i64)), (16 as i64));
    end = __t2;
    __pc = 4;
    }
    6 => {
    let __t3 = (env.ptr_add((pkBlock as u32), (16 as i64)) as u32);
    entry = __t3;
    __pc = 5;
    }
    7 => {
    let __t4 = env.fix::<u32>(ppBlock);
    pkBlock = __t4;
    __pc = 6;
    }
    8 => {
    __pc = if (env.ptr_key((entry as u32)) < env.ptr_key(end)) { 21 } else { 7 };
    }
    9 => {
    let __t5 = (env.ptr_add((entry as u32), (env.fix::<u8>(entry + 3) as i64)) as u32);
    entry = __t5;
    __pc = 8;
    }
    10 => {
    return entry;
    __pc = 1;
    }
    11 => {
    let __t6 = blocks;
    env.set_fix::<u32>(out, __t6);
    __pc = 10;
    }
    12 => {
    __pc = if (((env.fix::<i32>(entry + 8) as i32) == (key2 as i32)) && ((env.fix::<i32>(entry + 4) as i32) == (key1 as i32))) { 11 } else { 1 };
    }
    13 => {
    __pc = 8;
    }
    14 => {
    __pc = 1;
    }
    15 => {
    return (0 as u32);
    __pc = 14;
    }
    16 => {
    __pc = 12;
    }
    17 => {
    let __t7 = (env.ptr_add((entry as u32), (32 as i64)) as u32);
    blocks = __t7;
    __pc = 16;
    }
    18 => {
    __pc = 12;
    }
    19 => {
    let __t8 = (env.ptr_add((entry as u32), (16 as i64)) as u32);
    blocks = __t8;
    __pc = 18;
    }
    20 => {
    let __sw: i64 = ((env.fix::<u8>(entry + 0) as i64) as i64);
    __pc = if __sw == ((2 as i64) as i64) { 19 } else if __sw == ((3 as i64) as i64) { 19 } else if __sw == ((6 as i64) as i64) { 19 } else if __sw == ((4 as i64) as i64) { 17 } else if __sw == ((5 as i64) as i64) { 17 } else if __sw == ((1 as i64) as i64) { 15 } else if __sw == ((0 as i64) as i64) { 14 } else { 13 };
    }
    21 => {
    __pc = 20;
    }
    22 => {
    let __t9 = ppBlock;
    ppBlock = env.ptr_add(__t9, 4);
    __pc = 3;
    }
    23 => {
    end = env.ptr_add(env.ptr_add((pkBlock as u32), (env.fix::<i32>(pkBlock + 0) as i64)), (16 as i64));
    __pc = 22;
    }
    24 => {
    entry = (env.ptr_add((pkBlock as u32), (16 as i64)) as u32);
    __pc = 23;
    }
    25 => {
    pkBlock = env.fix::<u32>(ppBlock);
    __pc = 24;
    }
    26 => {
    ppBlock = env.fix::<u32>(list);
    __pc = 25;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
