pub fn g00424d20_fn_0(env: &mut Env, wanted: u32, object: u32) -> bool {
    let mut type_: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(type_ + 4);
    type_ = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (type_ != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (type_ == wanted) { 4 } else { 2 };
    }
    6 => {
    type_ = g00424d20_vdisp_1(env, object);
    __pc = 3;
    }
    7 => {
    __pc = if (object != PTR_NULL) { 6 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00424d20_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
