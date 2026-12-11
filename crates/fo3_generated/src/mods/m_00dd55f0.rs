pub fn g00dd55f0_m_FUN_00dd55f0_0(env: &mut Env, this_: u32, mut out: u32) -> () {
    let mut n: i32 = 0;
    let mut current: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (n as i32)) { 6 } else { 0 };
    }
    3 => {
    let __t1 = g00dd55f0_vdisp_1(env, env.fix::<u32>(this_ + 20), current);
    current = __t1;
    __pc = 1;
    }
    4 => {
    out = env.ptr_add(out, 20);
    __pc = 3;
    }
    5 => {
    let __t2 = (i as u32);
    env.set_fix::<u32>(out + 4, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = current;
    env.set_fix::<u32>(out + 0, __t3);
    __pc = 5;
    }
    7 => {
    i = 0;
    __pc = 2;
    }
    8 => {
    current = g00dd55f0_vdisp_2(env, env.fix::<u32>(this_ + 20));
    __pc = 7;
    }
    9 => {
    n = env.fix::<i32>(this_ + 24);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}

pub fn g00dd55f0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00dd55f0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
