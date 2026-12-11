pub fn g008aa830_m_ReleaseItems_0(env: &mut Env, this_: u32) -> () {
    let mut pBase: u32 = 0;
    let mut uiIndex: u32 = 0;
    let mut ppRefObject: u32 = 0;
    let mut pRefObject: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    uiIndex = ((uiIndex) + 1);
    __pc = if ((((uiIndex) + 1) as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 8 } else { 0 };
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 20) + ((uiIndex as u32) * 16)) + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(ppRefObject, __t2);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((({ let __v = env.fix::<i32>(((pRefObject + 4) as u32)) - 1; env.set_fix::<i32>(((pRefObject + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    __pc = if (pRefObject != 0) { 5 } else { 2 };
    }
    7 => {
    pRefObject = env.fix::<u32>(ppRefObject);
    __pc = 6;
    }
    8 => {
    ppRefObject = ((env.fix::<u32>(this_ + 20) + ((uiIndex as u32) * 16)) + 4);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u32>(this_ + 12) as u32) > (uiIndex as u32)) { 8 } else { 0 };
    }
    10 => {
    uiIndex = (0 as u32);
    __pc = 9;
    }
    11 => {
    __pc = 10;
    }
    12 => {
    pBase = (this_ as u32);
    __pc = 11;
    }
    13 => {
    __pc = if (env.fix::<u32>(this_ + 68) != 0) { 12 } else { 10 };
    }
    _ => { break; }
    }
    }
}

pub fn g008aa830_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g008aa830_vdisp_2(env: &mut Env, obj: u32, a0: f32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
