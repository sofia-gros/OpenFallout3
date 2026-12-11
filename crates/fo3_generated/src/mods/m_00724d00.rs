pub fn g00724d00_m_FUN_00724d00_0(env: &mut Env, this_: u32) -> () {
    let rec: u32 = env.alloc(12);
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if g00724d00_vdisp_4(env, (this_ + 28), rec) { 10 } else { 1 };
    }
    3 => {
    return;
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 2;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = 2;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    let __t2 = (env.fix::<i32>(rec + 4) as u32);
    env.set_fix::<u32>(this_ + 48, __t2);
    __pc = 8;
    }
    10 => {
    let __sw: i64 = ((env.fix::<i32>(rec + 0) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 9 } else if __sw == ((1 as i64) as i64) { 6 } else if __sw == ((2 as i64) as i64) { 4 } else { 2 };
    }
    11 => {
    let __t3: u32 = env.alloc(12);
    env.set_fix::<i32>(__t3, 2);
    env.set_fix::<i32>((__t3 + 4), 0);
    env.set_fix::<i32>((__t3 + 8), 0);
    env.copy_bytes(rec, __t3, 12);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00724d00_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00724d00_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00724d00_vdisp_3(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00724d00_vdisp_4(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
