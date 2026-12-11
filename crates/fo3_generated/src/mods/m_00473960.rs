pub fn g00473960_m_FUN_00473960_0(env: &mut Env, this_: u32, aArg: u32) -> () {
    let mut index: u32 = 0;
    let mut items: u32 = 0;
    let mut elem: u32 = 0;
    let mut count: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(items + ((count as u32) * 4));
    env.set_fix::<u32>((items + ((index as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>((env.ptr_add((this_ as u32), (20 as i64)) as u32));
    items = __t2;
    __pc = 1;
    }
    3 => {
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (24 as i64)) as u32), ((env.fix::<u32>((env.ptr_add((this_ as u32), (24 as i64)) as u32))) - 1));
    count = ((env.fix::<u32>((env.ptr_add((this_ as u32), (24 as i64)) as u32))) - 1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i16>(elem + 6) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    let __t3 = env.fix::<i16>(elem + 6);
    env.set_fix::<i16>(elem + 6, ((__t3) - 1));
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<u16>(elem + 4) as i32) != (0 as i32)) { 6 } else { 3 };
    }
    8 => {
    elem = env.fix::<u32>(items + ((index as u32) * 4));
    __pc = 7;
    }
    9 => {
    items = env.fix::<u32>((env.ptr_add((this_ as u32), (20 as i64)) as u32));
    __pc = 8;
    }
    10 => {
    index = (aArg as u32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}

pub fn g00473960_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
