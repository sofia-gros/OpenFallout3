pub fn g009e1570_m_GetConstraintSizeInfo_0(env: &mut Env, this_: u32, abEnabled: bool, apSizeInfo: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>(apSizeInfo + 4) as i32) * (8 as i32));
    env.set_fix::<i32>(apSizeInfo + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((3 as i32) * (env.fix::<i32>((env.ptr_add((this_ as u32), (28 as i64)) as u32)) as i32));
    env.set_fix::<i32>(apSizeInfo + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(apSizeInfo + 0, __t3);
    __pc = 0;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(apSizeInfo + 4, __t4);
    __pc = 3;
    }
    5 => {
    __pc = if abEnabled { 2 } else { 4 };
    }
    _ => { break; }
    }
    }
}
