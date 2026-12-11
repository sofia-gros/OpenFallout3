pub fn g004ed160_m_FUN_004ed160_0(env: &mut Env, this_: u32) -> () {
    let mut getter: u32 = 0;
    let mut holder: u32 = 0;
    let mut i: u32 = 0;
    let mut entry: u32 = 0;
    let mut same: bool = false;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (env.fix::<u16>(holder + 166) as u32)) { 10 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    let __t1 = 0;
    env.set_fix::<i32>(entry + 24, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if same { 4 } else { 1 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    same = ((g004ed160_vdisp_2(env, entry) as u32) == ((env.obj_base(25, 8) as u32) as u32));
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if (!(entry != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    entry = env.fix::<u32>(env.fix::<u32>(holder + 160) + ((i as u32) * 4));
    __pc = 9;
    }
    11 => {
    i = (0 as u32);
    __pc = 2;
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    __pc = if (!(holder != PTR_NULL)) { 12 } else { 11 };
    }
    14 => {
    holder = g004ed160_vdisp_3(env, getter);
    __pc = 13;
    }
    15 => {
    return;
    __pc = 14;
    }
    16 => {
    __pc = if (!(getter != PTR_NULL)) { 15 } else { 14 };
    }
    17 => {
    getter = g004ed160_vdisp_4(env, this_);
    __pc = 16;
    }
    _ => { break; }
    }
    }
}

pub fn g004ed160_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g004ed160_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g004ed160_vdisp_3(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g004ed160_vdisp_4(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
