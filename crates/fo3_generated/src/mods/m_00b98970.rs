pub fn g00b98970_m_HasListedItemInRange_0(env: &mut Env, this_: u32, aMin: u32, aMax: u32) -> bool {
    let mut p: u32 = 0;
    let mut uiValue: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(p + 4);
    p = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 7 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if ((((((((((((((((((((((((((((((((((uiValue as u32) == (650 as u32)) || ((uiValue as u32) == (653 as u32))) || ((uiValue as u32) == (654 as u32))) || ((uiValue as u32) == (657 as u32))) || ((uiValue as u32) == (658 as u32))) || ((uiValue as u32) == (661 as u32))) || ((uiValue as u32) == (662 as u32))) || ((uiValue as u32) == (665 as u32))) || ((uiValue as u32) == (684 as u32))) || ((uiValue as u32) == (42 as u32))) || ((uiValue as u32) == (692 as u32))) || ((uiValue as u32) == (693 as u32))) || ((uiValue as u32) == (688 as u32))) || ((uiValue as u32) == (691 as u32))) || ((uiValue as u32) == (696 as u32))) || ((uiValue as u32) == (699 as u32))) || ((uiValue as u32) == (667 as u32))) || ((uiValue as u32) == (668 as u32))) || ((uiValue as u32) == (41 as u32))) || ((uiValue as u32) == (672 as u32))) || ((uiValue as u32) == (675 as u32))) || ((uiValue as u32) == (676 as u32))) || ((uiValue as u32) == (679 as u32))) || ((uiValue as u32) == (680 as u32))) || ((uiValue as u32) == (702 as u32))) || ((uiValue as u32) == (705 as u32))) || ((uiValue as u32) == (710 as u32))) || ((uiValue as u32) == (711 as u32))) || ((uiValue as u32) == (706 as u32))) || ((uiValue as u32) == (709 as u32))) || ((uiValue as u32) == (714 as u32))) || ((uiValue as u32) == (717 as u32))) || ((uiValue as u32) == (701 as u32))) { 4 } else { 2 };
    }
    6 => {
    __pc = if (((uiValue as u32) <= (aMax as u32)) && ((uiValue as u32) >= (aMin as u32))) { 5 } else { 2 };
    }
    7 => {
    uiValue = (env.fix::<u16>(p + 0) as u32);
    __pc = 6;
    }
    8 => {
    p = (this_ + 44);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
