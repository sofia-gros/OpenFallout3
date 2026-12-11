pub fn g0091ec90_m_FUN_0091ec90_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 4;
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
    __pc = if ((i as i32) >= (0 as i32)) { 3 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    i = ((env.fix::<i32>(this_ + 132) as i32) - (1 as i32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g0091ec90_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
