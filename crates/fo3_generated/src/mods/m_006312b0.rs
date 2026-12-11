pub fn g006312b0_m_FUN_006312b0_0(env: &mut Env, this_: u32, index: i32, value: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>(((this_ + 116) + ((index as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((index as u32) as u32) <= (45 as u32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
