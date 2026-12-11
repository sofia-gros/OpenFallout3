pub fn g009474b0_m_FUN_00cc4180_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_g::<u32>(78, ((env.g::<u32>(78)) + 1));
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g009474b0_m_FUN_009474b0_0(env: &mut Env, this_: u32, iArg: i32) -> u32 {
    let mut pkObject: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return pkObject;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t1: u32 = env.alloc(16);
    g009474b0_m_FUN_00cc4180_2(env, __t1);
    pkObject = __t1;
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g009474b0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
