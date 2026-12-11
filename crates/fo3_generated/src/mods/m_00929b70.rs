pub fn g00929b70_m_AccumulateStats_0(env: &mut Env, this_: u32, apHolder: u32, aiStats: u32) -> () {
    let mut box_: u32 = 0;
    let mut t: i32 = 0;
    let mut b: u32 = 0;
    let mut nc: i32 = 0;
    let mut na: i32 = 0;
    let mut a: i32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (if ((env.fix::<i32>(this_ + 8) as i32) > (a as i32)) { env.fix::<i32>(this_ + 8) } else { a });
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    a = (env.fix::<u16>(env.fix::<u32>(box_) + 20) as i32);
    __pc = 1;
    }
    3 => {
    let __t2 = (na as u16);
    env.set_fix::<u16>(b + 20, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (nc as u16);
    env.set_fix::<u16>(b + 24, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (((env.fix::<u16>(b + 22) as i32) + (env.fix::<i32>(aiStats + ((2 as u32) * 4)) as i32)) as u16);
    env.set_fix::<u16>(b + 22, __t4);
    __pc = 4;
    }
    6 => {
    na = ((env.fix::<u16>(b + 20) as i32) + (env.fix::<i32>(aiStats + ((1 as u32) * 4)) as i32));
    __pc = 5;
    }
    7 => {
    nc = ((env.fix::<u16>(b + 24) as i32) + (env.fix::<i32>(aiStats + ((3 as u32) * 4)) as i32));
    __pc = 6;
    }
    8 => {
    b = box_;
    __pc = 7;
    }
    9 => {
    let __t5 = ((env.fix::<i32>(this_ + 20) as i32) + (env.fix::<i32>(aiStats + ((3 as u32) * 4)) as i32));
    env.set_fix::<i32>(this_ + 20, __t5);
    __pc = 8;
    }
    10 => {
    let __t6 = ((env.fix::<i32>(this_ + 16) as i32) + (env.fix::<i32>(aiStats + ((2 as u32) * 4)) as i32));
    env.set_fix::<i32>(this_ + 16, __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = ((env.fix::<i32>(this_ + 12) as i32) + (env.fix::<i32>(aiStats + ((1 as u32) * 4)) as i32));
    env.set_fix::<i32>(this_ + 12, __t7);
    __pc = 10;
    }
    12 => {
    let __t8 = (if ((env.fix::<i32>(this_ + 8) as i32) > (env.fix::<i32>(aiStats + ((1 as u32) * 4)) as i32)) { env.fix::<i32>(this_ + 8) } else { env.fix::<i32>(aiStats + ((1 as u32) * 4)) });
    env.set_fix::<i32>(this_ + 8, __t8);
    __pc = 11;
    }
    13 => {
    let __t9 = (if ((env.fix::<i32>(this_ + 8) as i32) > (t as i32)) { env.fix::<i32>(this_ + 8) } else { t });
    env.set_fix::<i32>(this_ + 8, __t9);
    __pc = 12;
    }
    14 => {
    t = env.fix::<i32>(aiStats + ((0 as u32) * 4));
    __pc = 13;
    }
    15 => {
    __pc = if (box_ != PTR_NULL) { 14 } else { 0 };
    }
    16 => {
    box_ = env.fix::<u32>((env.ptr_add((apHolder + 0), (40 as i64)) as u32));
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
