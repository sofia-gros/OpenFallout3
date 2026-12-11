pub fn g00de8830_m_CopyTransposedMatrix_0(env: &mut Env, this_: u32, afMatrix: u32) -> () {
    let mut dst: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(afMatrix + ((11 as u32) * 4));
    env.set_fix::<f32>((dst + ((14 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(afMatrix + ((14 as u32) * 4));
    env.set_fix::<f32>((dst + ((11 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(afMatrix + ((7 as u32) * 4));
    env.set_fix::<f32>((dst + ((13 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(afMatrix + ((13 as u32) * 4));
    env.set_fix::<f32>((dst + ((7 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(afMatrix + ((6 as u32) * 4));
    env.set_fix::<f32>((dst + ((9 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(afMatrix + ((9 as u32) * 4));
    env.set_fix::<f32>((dst + ((6 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(afMatrix + ((3 as u32) * 4));
    env.set_fix::<f32>((dst + ((12 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(afMatrix + ((12 as u32) * 4));
    env.set_fix::<f32>((dst + ((3 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>(afMatrix + ((2 as u32) * 4));
    env.set_fix::<f32>((dst + ((8 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>(afMatrix + ((8 as u32) * 4));
    env.set_fix::<f32>((dst + ((2 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>(afMatrix + ((1 as u32) * 4));
    env.set_fix::<f32>((dst + ((4 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>(afMatrix + ((4 as u32) * 4));
    env.set_fix::<f32>((dst + ((1 as u32) * 4)), __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<f32>(afMatrix + ((15 as u32) * 4));
    env.set_fix::<f32>((dst + ((15 as u32) * 4)), __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = env.fix::<f32>(afMatrix + ((10 as u32) * 4));
    env.set_fix::<f32>((dst + ((10 as u32) * 4)), __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = env.fix::<f32>(afMatrix + ((5 as u32) * 4));
    env.set_fix::<f32>((dst + ((5 as u32) * 4)), __t15);
    __pc = 14;
    }
    16 => {
    let __t16 = env.fix::<f32>(afMatrix + ((0 as u32) * 4));
    env.set_fix::<f32>((dst + ((0 as u32) * 4)), __t16);
    __pc = 15;
    }
    17 => {
    dst = (this_ as u32);
    __pc = 16;
    }
    _ => { break; }
    }
    }
}
