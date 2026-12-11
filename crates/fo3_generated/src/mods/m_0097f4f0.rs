pub fn g0097f4f0_m_FUN_0097f4f0_0(env: &mut Env, this_: u32) -> () {
    let mut islands: u32 = 0;
    let mut i: i32 = 0;
    let mut entities: u32 = 0;
    let mut j: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(islands + 4) as i32)) { 7 } else { 0 };
    }
    3 => {
    j = ((j) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((j as i32) < (env.fix::<i32>(entities + 4) as i32)) { 5 } else { 1 };
    }
    5 => {
    __pc = 3;
    }
    6 => {
    j = 0;
    __pc = 4;
    }
    7 => {
    entities = (env.fix::<u32>(env.fix::<u32>(islands + 0) + ((i as u32) * 4)) + 56);
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 2;
    }
    9 => {
    islands = (env.fix::<u32>(this_ + 12) + 40);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}

pub fn g0097f4f0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
