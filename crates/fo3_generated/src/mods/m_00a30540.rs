pub fn g00a30540_m_FUN_00a30540_0(env: &mut Env, this_: u32) -> () {
    let mut index: u32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = index;
    index = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((index as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if (env.fix::<u32>(entry + 8) != 0) { 3 } else { 1 };
    }
    5 => {
    entry = (env.fix::<u32>(this_ + 20) + ((index as u32) * 16));
    __pc = 4;
    }
    6 => {
    index = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a30540_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
