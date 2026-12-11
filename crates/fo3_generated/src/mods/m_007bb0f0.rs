pub fn g007bb0f0_m_FUN_007bb0f0_0(env: &mut Env, this_: u32, idx: i32, bit: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>(((this_ + 0) + ((idx as u32) * 4))) as i32) | (((1 as i32) << ((bit) as u32)) as i32));
    env.set_fix::<i32>(((this_ + 0) + ((idx as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = bit;
    env.set_fix::<i32>(((this_ + 0) + ((idx as u32) * 4)), __t2);
    __pc = 0;
    }
    3 => {
    __pc = if (env.cell::<i8>(81, ((((idx as i32) * (8 as i32)) as u32) * 1) as usize) != 0) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
