pub fn g00c4a9c0_m_ReleaseBuffer_0(env: &mut Env, this_: u32, a: u8) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t4);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if (a != 0) { 5 } else { 1 };
    }
    7 => {
    i = ((i) + 1);
    __pc = 8;
    }
    8 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 8) as u32)) { 7 } else { 6 };
    }
    9 => {
    i = 0;
    __pc = 8;
    }
    10 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 9 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00c4a9c0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
