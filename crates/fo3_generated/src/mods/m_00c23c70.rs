pub fn g00c23c70_m_SubtractFrom_0(env: &mut Env, this_: u32, dst: u32, sub: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (9 as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (env.x87_sub((env.fix::<f32>((dst + ((i as u32) * 4))) as f64), (env.fix::<f32>(sub + ((i as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((dst + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
