pub fn g00e11d80_m_SetValueForAllNodes_0(env: &mut Env, this_: u32, aiIndex: i32, afValue: f32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 2;
    }
    2 => {
    __pc = if true { 6 } else { 0 };
    }
    3 => {
    __pc = 0;
    }
    4 => {
    __pc = if (!(p != PTR_NULL)) { 3 } else { 1 };
    }
    5 => {
    let __t1 = env.fix::<u32>((p as u32));
    p = __t1;
    __pc = 4;
    }
    6 => {
    let __t2 = afValue;
    env.set_fix::<f32>((env.ptr_add(env.ptr_add((p as u32), (48 as i64)), (((aiIndex as i32) * (4 as i32)) as i64)) as u32), __t2);
    __pc = 5;
    }
    7 => {
    __pc = if (p != PTR_NULL) { 2 } else { 0 };
    }
    8 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (20 as i64)) as u32));
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
