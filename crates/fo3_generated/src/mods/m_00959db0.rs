pub fn g00959db0_m_FUN_00959db0_0(env: &mut Env, this_: u32, output: u32) -> () {
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((this_ + 32) + ((11 as u32) * 4));
    env.set_fix::<f32>((output + ((11 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>((this_ + 32) + ((10 as u32) * 4));
    env.set_fix::<f32>((output + ((10 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>((this_ + 32) + ((9 as u32) * 4));
    env.set_fix::<f32>((output + ((9 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>((this_ + 32) + ((8 as u32) * 4));
    env.set_fix::<f32>((output + ((8 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>((this_ + 32) + ((7 as u32) * 4));
    env.set_fix::<f32>((output + ((7 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>((this_ + 32) + ((6 as u32) * 4));
    env.set_fix::<f32>((output + ((6 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>((this_ + 32) + ((5 as u32) * 4));
    env.set_fix::<f32>((output + ((5 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>((this_ + 32) + ((4 as u32) * 4));
    env.set_fix::<f32>((output + ((4 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>((this_ + 32) + ((3 as u32) * 4));
    env.set_fix::<f32>((output + ((3 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>((this_ + 32) + ((2 as u32) * 4));
    env.set_fix::<f32>((output + ((2 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>((this_ + 32) + ((1 as u32) * 4));
    env.set_fix::<f32>((output + ((1 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>((this_ + 32) + ((0 as u32) * 4));
    env.set_fix::<f32>((output + ((0 as u32) * 4)), __t12);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
