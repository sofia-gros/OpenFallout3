pub fn g00c80330_fn_0(env: &mut Env, abSet: bool, node: u32) -> () {
    let mut f: u32 = 0;
    let mut child: u32 = 0;
    let mut i: u32 = 0;
    let mut arr: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((i as u32) < (env.fix::<u16>(child + 166) as u32)) { 6 } else { 0 };
    }
    2 => {
    i = ((i) + 1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (item != 0) { 3 } else { 2 };
    }
    5 => {
    item = env.fix::<u32>(arr + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    arr = env.fix::<u32>(child + 160);
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 1;
    }
    8 => {
    __pc = if (child != 0) { 7 } else { 0 };
    }
    9 => {
    child = g00c80330_vdisp_1(env, node);
    __pc = 8;
    }
    10 => {
    let __t1 = (((env.fix::<u16>(f + 12) as i32) | (32 as i32)) as u16);
    env.set_fix::<u16>(f + 12, __t1);
    __pc = 9;
    }
    11 => {
    let __t2 = (((env.fix::<u16>(f + 12) as i32) & (4093 as i32)) as u16);
    env.set_fix::<u16>(f + 12, __t2);
    __pc = 9;
    }
    12 => {
    __pc = if abSet { 10 } else { 11 };
    }
    13 => {
    __pc = if (f != 0) { 12 } else { 9 };
    }
    14 => {
    f = env.fix::<u32>(node + 28);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}

pub fn g00c80330_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
