pub fn g00a35fc0_m_SetSlotValue_0(env: &mut Env, this_: u32, usIndex: u16, pValue: u32) -> () {
    let mut arr: u32 = 0;
    let mut slot: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>((env.ptr_add((pValue as u32), (48 as i64)) as u32)) as i32) | (128 as i32));
    env.set_fix::<i32>((env.ptr_add((pValue as u32), (48 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (pValue != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    let __t2 = pValue;
    env.set_fix::<u32>((env.ptr_add((slot as u32), (4 as i64)) as u32), __t2);
    __pc = 2;
    }
    4 => {
    slot = env.fix::<u32>((env.ptr_add((arr as u32), (((usIndex as i32) * (4 as i32)) as i64)) as u32));
    __pc = 3;
    }
    5 => {
    arr = env.fix::<u32>((env.ptr_add((this_ as u32), (60 as i64)) as u32));
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
