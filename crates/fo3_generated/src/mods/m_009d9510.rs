pub fn g009d9510_m_FUN_009d9510_0(env: &mut Env, this_: u32, result: u32, mut arg: u32) -> () {
    let mut i: i32 = 0;
    let mut e: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) - 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) >= (0 as i32)) { 6 } else { 0 };
    }
    3 => {
    __pc = 0;
    }
    4 => {
    __pc = if env.fix::<bool>(result + 4) { 3 } else { 1 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    e = (env.fix::<u32>(this_ + 336) + ((i as u32) * 16));
    __pc = 5;
    }
    7 => {
    i = ((env.fix::<i32>(this_ + 340) as i32) - (1 as i32));
    __pc = 2;
    }
    8 => {
    let __t2 = (env.fix::<i32>(env.fix::<u32>(this_ + 8) + 108) as u32);
    arg = __t2;
    __pc = 7;
    }
    9 => {
    __pc = if (!(arg != PTR_NULL)) { 8 } else { 7 };
    }
    _ => { break; }
    }
    }
}

pub fn g009d9510_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: u32, a3: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
