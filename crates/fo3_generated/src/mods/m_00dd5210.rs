pub fn g00dd5210_m_FillRecords_0(env: &mut Env, this_: u32, mut records: u32) -> () {
    let mut count: i32 = 0;
    let mut value: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((count as i32) != (0 as i32)) { 6 } else { 0 };
    }
    2 => {
    count = ((count) - 1);
    __pc = 1;
    }
    3 => {
    let __t1 = g00dd5210_vdisp_1(env, env.fix::<u32>(this_ + 8), value);
    value = __t1;
    __pc = 2;
    }
    4 => {
    records = env.ptr_add(records, 20);
    __pc = 3;
    }
    5 => {
    let __t2 = 0;
    env.set_fix::<i32>(records + 4, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = value;
    env.set_fix::<i32>(records + 0, __t3);
    __pc = 5;
    }
    7 => {
    __pc = if ((count as i32) > (0 as i32)) { 6 } else { 0 };
    }
    8 => {
    value = g00dd5210_vdisp_2(env, env.fix::<u32>(this_ + 8));
    __pc = 7;
    }
    9 => {
    count = env.fix::<i32>(this_ + 12);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}

pub fn g00dd5210_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00dd5210_vdisp_2(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
