pub fn g0047af10_m_FUN_0047af10_0(env: &mut Env, this_: u32) -> () {
    let mut row: u32 = 0;
    let mut col: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    row = ((row) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((row as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 6 } else { 0 };
    }
    3 => {
    col = ((col) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((col as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 5 } else { 1 };
    }
    5 => {
    __pc = 3;
    }
    6 => {
    col = (0 as u32);
    __pc = 4;
    }
    7 => {
    row = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g0047af10_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
