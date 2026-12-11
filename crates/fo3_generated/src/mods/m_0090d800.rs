pub fn g0090d800_m_FUN_0090d800_0(env: &mut Env, this_: u32) -> () {
    let mut source: u32 = 0;
    let mut type_: u8 = 0;
    let mut kind: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 0;
    }
    3 => {
    __pc = if ((kind as i32) == (10 as i32)) { 2 } else { 0 };
    }
    4 => {
    __pc = if ((kind as i32) == (8 as i32)) { 1 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if ((((type_ as i32) != (7 as i32)) && ((type_ as i32) != (6 as i32))) && (((kind as i32) == (11 as i32)) || ((kind as i32) == (9 as i32)))) { 5 } else { 4 };
    }
    7 => {
    kind = env.fix::<i32>(source + 12);
    __pc = 6;
    }
    8 => {
    type_ = env.fix::<u8>(this_ + 216);
    __pc = 7;
    }
    9 => {
    __pc = if (source != PTR_NULL) { 8 } else { 0 };
    }
    10 => {
    source = env.fix::<u32>(this_ + 16);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}

pub fn g0090d800_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0090d800_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
