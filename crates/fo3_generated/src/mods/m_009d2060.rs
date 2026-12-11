pub fn g009d2060_m_NotifyAll_0(env: &mut Env, this_: u32, value: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 16) as i32)) { 4 } else { 1 };
    }
    4 => {
    __pc = 2;
    }
    5 => {
    i = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009d2060_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g009d2060_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
