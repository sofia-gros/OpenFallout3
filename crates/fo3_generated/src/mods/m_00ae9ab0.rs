pub fn g00ae9ab0_m_CopyEntriesToTarget_0(env: &mut Env, this_: u32, pkTarget: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (6 as u32)) { 3 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00ae9ab0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
