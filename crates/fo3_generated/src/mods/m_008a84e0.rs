pub fn g008a84e0_m_ResetIfFlagClear_0(env: &mut Env, this_: u32) -> () {
    let mut value: u8 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>((env.ptr_add((this_ as u32), (24 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>((env.ptr_add((this_ as u32), (20 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (!(((value as i32) & (1 as i32)) != 0)) { 2 } else { 0 };
    }
    4 => {
    i = ((i) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as i32) < (5 as i32)) { 6 } else { 3 };
    }
    6 => {
    let __t3 = (((value as i32) >> ((1) as u32)) as u8);
    value = __t3;
    __pc = 4;
    }
    7 => {
    i = 0;
    __pc = 5;
    }
    8 => {
    value = env.fix::<u8>((env.ptr_add((this_ as u32), (8 as i64)) as u32));
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
