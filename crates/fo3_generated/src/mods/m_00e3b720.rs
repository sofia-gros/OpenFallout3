pub fn g00e3b720_m_FUN_00e3b720_0(env: &mut Env, this_: u32, info: u32) -> () {
    let mut zero: i32 = 0;
    let mut count: i32 = 0;
    let mut total: i32 = 0;
    let mut size: i32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = total;
    env.set_fix::<i32>((info + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = total;
    env.set_fix::<i32>((info + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = size;
    env.set_fix::<i32>((info + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = ((size as i32) + (16 as i32));
    size = __t4;
    __pc = 3;
    }
    5 => {
    let __t5 = ((total as i32) * (2 as i32));
    total = __t5;
    __pc = 4;
    }
    6 => {
    size = (((((((count as i32) * (1332 as i32)) as i32) + (83 as i32)) as i64) & (4294967280 as i64)) as i32);
    __pc = 5;
    }
    7 => {
    total = ((count as i32) * (3 as i32));
    __pc = 6;
    }
    8 => {
    count = env.fix::<i32>(this_ + 28);
    __pc = 7;
    }
    9 => {
    let __t6 = 12;
    env.set_fix::<i32>((info + ((5 as u32) * 4)), __t6);
    __pc = 8;
    }
    10 => {
    let __t7 = 16;
    env.set_fix::<i32>((info + ((1 as u32) * 4)), __t7);
    __pc = 9;
    }
    11 => {
    let __t8 = zero;
    env.set_fix::<i32>((info + ((0 as u32) * 4)), __t8);
    __pc = 10;
    }
    12 => {
    let __t9 = zero;
    env.set_fix::<i32>((info + ((3 as u32) * 4)), __t9);
    __pc = 11;
    }
    13 => {
    let __t10 = zero;
    env.set_fix::<i32>((info + ((2 as u32) * 4)), __t10);
    __pc = 12;
    }
    14 => {
    zero = 0;
    __pc = 13;
    }
    15 => {
    let __t11 = ((this_ + 12) as i32);
    env.set_fix::<i32>((info + ((4 as u32) * 4)), __t11);
    __pc = 14;
    }
    _ => { break; }
    }
    }
}
