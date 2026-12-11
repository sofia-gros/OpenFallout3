pub fn g00c5dea0_m_FUN_00c5dea0_0(env: &mut Env, this_: u32) -> () {
    let mut count: u32 = 0;
    let mut i: u32 = 0;
    let mut e: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (count as u32)) { 5 } else { 0 };
    }
    3 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(((e as u32) + ((216 as u32) * 1)), __t1);
    __pc = 1;
    }
    4 => {
    __pc = if (e != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    e = (env.fix::<i32>(env.fix::<u32>((env.ptr_add((this_ as u32), (208 as i64)) as u32)) + ((i as u32) * 4)) as u32);
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 2;
    }
    7 => {
    count = (env.fix::<u16>((env.ptr_add((this_ as u32), (214 as i64)) as u32)) as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
