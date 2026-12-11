pub fn g0078db00_m_FUN_0078db00_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut k: i32 = 0;
    let mut j: u32 = 0;
    let mut o: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (2 as i32)) { 14 } else { 0 };
    }
    3 => {
    let __t1 = j;
    j = ((__t1) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((j as u32) < (env.fix::<u32>((this_ + 36) + ((k as u32) * 4)) as u32)) { 7 } else { 1 };
    }
    5 => {
    __pc = 3;
    }
    6 => {
    __pc = if (((o != PTR_NULL) && g0078db00_vdisp_2(env, o)) && (!g0078db00_vdisp_3(env, o, 0))) { 5 } else { 3 };
    }
    7 => {
    o = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((j as u32) * 4));
    __pc = 6;
    }
    8 => {
    j = env.fix::<u32>((this_ + 20) + ((k as u32) * 4));
    __pc = 4;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    let __t2 = 2;
    k = __t2;
    __pc = 9;
    }
    11 => {
    __pc = 8;
    }
    12 => {
    let __t3 = 3;
    k = __t3;
    __pc = 11;
    }
    13 => {
    let __sw: i64 = ((i as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 12 } else if __sw == ((1 as i64) as i64) { 10 } else { 8 };
    }
    14 => {
    k = 3;
    __pc = 13;
    }
    15 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g0078db00_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0078db00_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g0078db00_vdisp_3(env: &mut Env, obj: u32, a0: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
