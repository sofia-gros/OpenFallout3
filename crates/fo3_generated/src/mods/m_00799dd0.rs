pub fn g00799dd0_m_Clear_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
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
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00799dd0_m_FUN_00799dd0_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut o: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>((this_ + 140) + 8) as u32)) { 6 } else { 1 };
    }
    4 => {
    __pc = 2;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    o = env.fix::<u32>(env.fix::<u32>((this_ + 140) + 4) + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00799dd0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00799dd0_vdisp_3(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00799dd0_vdisp_4(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
