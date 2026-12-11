pub fn g0082ffc0_m_CreateCubeOrRelease_0(env: &mut Env, this_: u32) -> bool {
    let mut pkRenderer: u32 = 0;
    let mut p1: u32 = 0;
    let mut p2: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (68 as i64)) as u32), __t1);
    __pc = 1;
    }
    3 => {
    let __t2: u32 = p2;
    if __t2 != PTR_NULL {
    g0082ffc0_vdisp_1(env, __t2);
    }
    let _ = ();
    __pc = 2;
    }
    4 => {
    __pc = if (p2 != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    p2 = env.fix::<u32>((env.ptr_add((this_ as u32), (68 as i64)) as u32));
    __pc = 4;
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (68 as i64)) as u32), __t3);
    __pc = 6;
    }
    8 => {
    let __t4: u32 = p1;
    if __t4 != PTR_NULL {
    g0082ffc0_vdisp_1(env, __t4);
    }
    let _ = ();
    __pc = 7;
    }
    9 => {
    __pc = if (p1 != PTR_NULL) { 8 } else { 6 };
    }
    10 => {
    p1 = env.fix::<u32>((env.ptr_add((this_ as u32), (68 as i64)) as u32));
    __pc = 9;
    }
    11 => {
    __pc = if (!g0082ffc0_vdisp_2(env, pkRenderer, (this_ as u32))) { 10 } else { 5 };
    }
    12 => {
    __pc = if (pkRenderer != PTR_NULL) { 11 } else { 5 };
    }
    13 => {
    pkRenderer = env.gptr(8);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0082ffc0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0082ffc0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
