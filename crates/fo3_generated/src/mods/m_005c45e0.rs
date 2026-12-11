pub fn g005c45e0_m_FUN_005c45e0_0(env: &mut Env, this_: u32) -> u32 {
    let mut result: u32 = 0;
    let mut index: u32 = 0;
    let mut bucket: u32 = 0;
    let mut __pc: u32 = 16;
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
    __pc = if ((index as u32) < (20 as u32)) { 13 } else { 1 };
    }
    3 => {
    bucket = env.ptr_add(bucket, 4);
    __pc = 2;
    }
    4 => {
    index = ((index) + 1);
    __pc = 3;
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(result + 92, __t1);
    __pc = 5;
    }
    7 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(result + 88, __t2);
    __pc = 6;
    }
    8 => {
    let __t3 = env.fix::<u32>(env.fix::<u32>(bucket) + 92);
    env.set_fix::<u32>(bucket, __t3);
    __pc = 7;
    }
    9 => {
    let __t4 = bucket;
    env.set_fix::<u32>(env.fix::<u32>(result + 92) + 88, __t4);
    __pc = 8;
    }
    10 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(bucket, __t5);
    __pc = 7;
    }
    11 => {
    __pc = if (env.fix::<u32>(result + 92) != PTR_NULL) { 9 } else { 10 };
    }
    12 => {
    let __t6 = env.fix::<u32>(bucket);
    result = __t6;
    __pc = 11;
    }
    13 => {
    __pc = if (env.fix::<u32>(bucket) != PTR_NULL) { 12 } else { 4 };
    }
    14 => {
    bucket = (this_ + 4);
    __pc = 13;
    }
    15 => {
    index = (0 as u32);
    __pc = 14;
    }
    16 => {
    result = (0 as u32);
    __pc = 15;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
