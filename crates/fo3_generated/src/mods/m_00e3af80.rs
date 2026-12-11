pub fn g00e3af80_m_FUN_00e3af80_0(env: &mut Env, this_: u32, bFlag: bool, pOut: u32) -> () {
    let mut u: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((u as u32) * (8 as u32));
    env.set_fix::<u32>((pOut + ((0 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = u;
    env.set_fix::<u32>((pOut + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    u = env.fix::<u32>((env.ptr_add((this_ as u32), (28 as i64)) as u32));
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>((pOut + ((0 as u32) * 4)), __t3);
    __pc = 0;
    }
    5 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>((pOut + ((1 as u32) * 4)), __t4);
    __pc = 4;
    }
    6 => {
    __pc = if bFlag { 3 } else { 5 };
    }
    _ => { break; }
    }
    }
}
