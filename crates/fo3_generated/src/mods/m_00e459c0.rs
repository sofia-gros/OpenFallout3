pub fn g00e459c0_m_SetBitMaskFlags_0(env: &mut Env, this_: u32, a: i32, b: i32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (32 as i32)) { 6 } else { 0 };
    }
    3 => {
    let __t1 = ((env.fix::<i32>(((env.ptr_add((this_ as u32), (52 as i64)) as u32) + ((i as u32) * 4))) as i32) | (a as i32));
    env.set_fix::<i32>(((env.ptr_add((this_ as u32), (52 as i64)) as u32) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    __pc = if (((b as i32) & (((1 as i32) << ((i) as u32)) as i32)) != 0) { 3 } else { 1 };
    }
    5 => {
    let __t2 = ((env.fix::<i32>(((env.ptr_add((this_ as u32), (52 as i64)) as u32) + ((i as u32) * 4))) as i32) | (b as i32));
    env.set_fix::<i32>(((env.ptr_add((this_ as u32), (52 as i64)) as u32) + ((i as u32) * 4)), __t2);
    __pc = 4;
    }
    6 => {
    __pc = if (((a as i32) & (((1 as i32) << ((i) as u32)) as i32)) != 0) { 5 } else { 4 };
    }
    7 => {
    i = 0;
    __pc = 2;
    }
    8 => {
    return;
    __pc = 7;
    }
    9 => {
    let __t4 = (1 as i8);
    env.set_fix::<i8>(((this_ as u32) + ((48 as u32) * 1)), __t4);
    __pc = 8;
    }
    10 => {
    __pc = if ((!(a != 0)) && (!(b != 0))) { 9 } else { 7 };
    }
    _ => { break; }
    }
    }
}
