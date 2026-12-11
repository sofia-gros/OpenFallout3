pub fn g005693a0_m_FUN_005693a0_0(env: &mut Env, this_: u32) -> u32 {
    let mut target: u32 = 0;
    let mut value: u32 = 0;
    let mut record: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(record + 8);
    __pc = 1;
    }
    3 => {
    __pc = if (record != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    record = (env.ptr_add(value, (-((16 as i64)))) as u32);
    __pc = 3;
    }
    5 => {
    __pc = if (value != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    value = g005693a0_vdisp_1(env, target);
    __pc = 5;
    }
    7 => {
    return (0 as u32);
    __pc = 6;
    }
    8 => {
    __pc = if (!(target != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    target = env.fix::<u32>((this_ + 8));
    __pc = 8;
    }
    10 => {
    __pc = if (this_ != PTR_NULL) { 9 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g005693a0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
