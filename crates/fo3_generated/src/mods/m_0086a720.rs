pub fn g0086a720_m_NiDepthStencilBuffer_3(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g0086a720_m_Create_0(env: &mut Env, this_: u32, width: u32, height: u32, arg2: u32, format: u32, samples: u32) -> u32 {
    let mut buffer: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return buffer;
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    let __t1: u32 = buffer;
    if __t1 != PTR_NULL {
    g0086a720_vdisp_1(env, __t1);
    }
    let _ = ();
    __pc = 2;
    }
    4 => {
    __pc = if (!g0086a720_vdisp_2(env, buffer, format, samples)) { 3 } else { 1 };
    }
    5 => {
    let __t2 = height;
    env.set_fix::<u32>(buffer + 12, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = width;
    env.set_fix::<u32>(buffer + 8, __t3);
    __pc = 5;
    }
    7 => {
    let __t4: u32 = env.alloc(20);
    g0086a720_m_NiDepthStencilBuffer_3(env, __t4);
    buffer = __t4;
    __pc = 6;
    }
    8 => {
    return (0 as u32);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u32>(format + 4) as u32) != (15 as u32)) { 8 } else { 7 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0086a720_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0086a720_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
