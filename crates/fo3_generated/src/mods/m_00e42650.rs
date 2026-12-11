pub fn g00e42650_m_FUN_00e42650_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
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
    __pc = if ((i as i32) < (count as i32)) { 3 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    count = env.fix::<i32>(this_ + 12);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00e42650_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
