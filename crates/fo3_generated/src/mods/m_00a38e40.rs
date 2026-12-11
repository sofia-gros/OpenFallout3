pub fn g00a38e40_m_FUN_00a38e40_0(env: &mut Env, this_: u32, apNewInterpolator: u32, unused: u32) -> () {
    let mut pOld: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (apNewInterpolator != 0) { 1 } else { 0 };
    }
    3 => {
    let __t1 = apNewInterpolator;
    env.set_fix::<u32>(this_ + 52, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((({ let __v = env.fix::<i32>((((pOld as u32) + 4) as u32)) - 1; env.set_fix::<i32>((((pOld as u32) + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    __pc = if (pOld != 0) { 5 } else { 3 };
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    __pc = if (pOld == apNewInterpolator) { 7 } else { 6 };
    }
    9 => {
    pOld = env.fix::<u32>(this_ + 52);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}

pub fn g00a38e40_m_DeleteThis_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let _ = ();
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a38e40_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);
    if __v == 0x00e2087c {
        return g00a38e40_m_DeleteThis_2(env, obj);
    }
    ()
}
