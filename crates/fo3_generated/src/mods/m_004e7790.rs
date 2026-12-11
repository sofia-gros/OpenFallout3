pub fn g004e7790_m_FUN_004e7790_0(env: &mut Env, this_: u32, pkArg: u32) -> () {
    let mut pkSrc: u32 = 0;
    let kVec: u32 = env.alloc(12);
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(pkSrc + 8);
    env.set_fix::<u32>(kVec + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u32>(pkSrc + 4);
    env.set_fix::<u32>(kVec + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<u32>(pkSrc + 0);
    env.set_fix::<u32>(kVec + 0, __t3);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    pkSrc = g004e7790_vdisp_2(env, this_);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g004e7790_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g004e7790_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
