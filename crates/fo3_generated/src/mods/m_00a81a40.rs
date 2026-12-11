pub fn g00a81a40_m_FUN_00a81a40_0(env: &mut Env, this_: u32, ai: i32) -> i32 {
    let mut pSlot: u32 = 0;
    let mut value: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((value as i32) == ((-1) as i32)) { 0 } else { (if (((value as u32) as u32) >= ((env.fix::<i32>((env.ptr_add(pSlot, (12 as i64)) as u32)) as u32) as u32)) { ((((env.fix::<i32>((env.ptr_add(pSlot, (4 as i64)) as u32)) as i32) - (value as i32)) as i32) + (env.fix::<i32>((env.ptr_add(pSlot, (12 as i64)) as u32)) as i32)) } else { ((env.fix::<i32>((env.ptr_add(pSlot, (12 as i64)) as u32)) as i32) - (value as i32)) }) });
    __pc = 0;
    }
    2 => {
    value = env.fix::<i32>((env.ptr_add(pSlot, (8 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    pSlot = env.ptr_add(env.ptr_add((this_ as u32), (8 as i64)), (((ai as i32) * (16 as i32)) as i64));
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
