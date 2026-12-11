pub fn g00a76960_m_DisableCollisionPair_0(env: &mut Env, this_: u32, iLayerA: i32, iLayerB: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(((this_ + 52) + ((iLayerB as u32) * 4))) as u32) & ((!((1 as i32) << ((iLayerA) as u32))) as u32));
    env.set_fix::<u32>(((this_ + 52) + ((iLayerB as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(((this_ + 52) + ((iLayerA as u32) * 4))) as u32) & ((!((1 as i32) << ((iLayerB) as u32))) as u32));
    env.set_fix::<u32>(((this_ + 52) + ((iLayerA as u32) * 4)), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
