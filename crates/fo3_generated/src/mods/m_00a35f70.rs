pub fn g00a35f70_m_SetSlotEntry_0(env: &mut Env, this_: u32, usIndex: u16, a2: u32, a3: u16, a4: u32) -> () {
    let mut iOffset: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>((env.ptr_add((a2 as u32), (48 as i64)) as u32)) as i32) | (128 as i32));
    env.set_fix::<i32>((env.ptr_add((a2 as u32), (48 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (a2 != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    let __t2 = a3;
    env.set_fix::<u16>((env.fix::<u32>((env.ptr_add((env.fix::<u32>((env.ptr_add((this_ as u32), (60 as i64)) as u32)) as u32), (iOffset as i64)) as u32)) as u32), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = a4;
    env.set_fix::<u32>((env.ptr_add(env.fix::<u32>((env.ptr_add((env.fix::<u32>((env.ptr_add((this_ as u32), (60 as i64)) as u32)) as u32), (iOffset as i64)) as u32)), (8 as i64)) as u32), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = a2;
    env.set_fix::<u32>((env.ptr_add(env.fix::<u32>((env.ptr_add((env.fix::<u32>((env.ptr_add((this_ as u32), (60 as i64)) as u32)) as u32), (iOffset as i64)) as u32)), (4 as i64)) as u32), __t4);
    __pc = 4;
    }
    6 => {
    iOffset = ((usIndex as i32) * (4 as i32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
