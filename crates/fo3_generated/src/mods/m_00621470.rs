pub fn g00621470_m_FUN_00621470_0(env: &mut Env, this_: u32, callback: u32, data: u32, key: i32) -> () {
    let mut link: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (link != PTR_NULL) { 7 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(link + 4);
    link = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    __pc = if (((g00621470_vdisp_2(env, env.fix::<u32>(link + 0)) as i32) == (key as i32)) && g00621470_vdisp_3(env, env.fix::<u32>(link + 0), 0)) { 4 } else { 3 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (!(env.fix::<u32>(link + 0) != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    link = (env.obj_base(93, 8) as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00621470_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00621470_vdisp_2(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00621470_vdisp_3(env: &mut Env, obj: u32, a0: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
