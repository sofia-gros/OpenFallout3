pub fn g006a6120_fn_0(env: &mut Env, firstRaw: u32, secondRaw: u32) -> () {
    let mut firstObject: u32 = 0;
    let mut secondObject: u32 = 0;
    let mut value: f32 = 0.0;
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
    __pc = if ((secondObject as u32) != (env.gptr(1) as u32)) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    value = env.g::<f32>(192);
    __pc = 5;
    }
    7 => {
    secondObject = (secondRaw as u32);
    __pc = 6;
    }
    8 => {
    firstObject = (firstRaw as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g006a6120_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g006a6120_vdisp_2(env: &mut Env, obj: u32, a0: i32, a1: i32, a2: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g006a6120_vdisp_3(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g006a6120_vdisp_4(env: &mut Env, obj: u32, a0: u32, a1: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
