use crate::vv112_640000::m6::*;
#[test]
fn compare_always_names() { let mut l=Vec::new(); assert_eq!(compare_entries(255.0,"b","a",&mut l),1); assert_eq!(l.len(),3); }
#[test]
fn fade_clamp() { let g=FadeGlobals{sq_src:[10,0,5],curve:[0,100,50,0,100,50],span:2.0,delta:1.0,now:0}; let mut l=Vec::new(); let h=compass_fade(3.0,0.0,0.0,10.0,1.0,g,&mut l); assert_eq!(h,2.0); assert!(l.iter().any(|s| s.contains("set_trait(4009,1"))); }
#[test]
fn alpha_tree() { let inv=AlphaTile{ty:1,value:0,children:vec![]}; let t=AlphaTile{ty:1,value:0,children:vec![]}; let mut l=Vec::new(); propagate_alpha_tree(&t,&inv,2.0,&mut l); assert!(l.iter().any(|s| s.contains("255"))); }
#[test]
fn ranked_entry() { let mut l=Vec::new(); enqueue_ranked_entry(7,3,10,false,42,&mut l); assert_eq!(l.len(),1); let mut l2=Vec::new(); enqueue_ranked_entry(7,30,10,false,42,&mut l2); assert!(l2.is_empty()); }
#[test]
fn hacking_ctor() { let mut l=Vec::new(); let (_,bc)=construct_hacking_menu(&mut l); assert_eq!(bc,u32::MAX); assert!(l.iter().any(|s| s.contains("UIHackingFanHumLP,49"))); }
