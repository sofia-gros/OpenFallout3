pub fn g00828f10_fn_0(env: &mut Env, pkTexture: u32) -> u32 {
    let mut uiTreeBlockIndex: u32 = 0;
    let mut uiWidth: u32 = 0;
    let mut uiHeight: u32 = 0;
    let mut uiSize: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return uiTreeBlockIndex;
    __pc = 0;
    }
    2 => {
    let __t1 = (4 as u32);
    uiTreeBlockIndex = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (3 as u32);
    uiTreeBlockIndex = __t2;
    __pc = 1;
    }
    4 => {
    let __t3 = (2 as u32);
    uiTreeBlockIndex = __t3;
    __pc = 1;
    }
    5 => {
    let __t4 = (1 as u32);
    uiTreeBlockIndex = __t4;
    __pc = 1;
    }
    6 => {
    __pc = if ((uiSize as u32) >= (128 as u32)) { 5 } else { 1 };
    }
    7 => {
    __pc = if ((uiSize as u32) >= (256 as u32)) { 4 } else { 6 };
    }
    8 => {
    __pc = if ((uiSize as u32) >= (512 as u32)) { 3 } else { 7 };
    }
    9 => {
    __pc = if ((uiSize as u32) >= (1024 as u32)) { 2 } else { 8 };
    }
    10 => {
    uiSize = (if ((uiHeight as u32) > (uiWidth as u32)) { uiHeight } else { uiWidth });
    __pc = 9;
    }
    11 => {
    uiHeight = g00828f10_vdisp_1(env, pkTexture);
    __pc = 10;
    }
    12 => {
    uiWidth = g00828f10_vdisp_2(env, pkTexture);
    __pc = 11;
    }
    13 => {
    uiTreeBlockIndex = (0 as u32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00828f10_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00828f10_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
