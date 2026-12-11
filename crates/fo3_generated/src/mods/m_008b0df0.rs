pub fn g008b0df0_fn_0(env: &mut Env, self_: u32, arg1: i32) -> () {
    let mut uc: u8 = 0;
    let mut kItem: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = uc;
    uc = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((uc as u8) < (env.fix::<u8>(self_ + 13) as u8)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if (env.fix::<u32>(kItem + 0) != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    kItem = (env.fix::<u32>(self_ + 20) + ((uc as u32) * 24));
    __pc = 4;
    }
    6 => {
    uc = (0 as u8);
    __pc = 2;
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u8>(self_ + 14) as i32) == (1 as i32)) { 8 } else { 6 };
    }
    _ => { break; }
    }
    }
}

pub fn g008b0df0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
