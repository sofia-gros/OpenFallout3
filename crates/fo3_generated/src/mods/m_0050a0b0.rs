pub fn g0050a0b0_m_BGSImpactDataSet_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (5 as u8);
    env.set_fix::<u8>(this_ + 4, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
