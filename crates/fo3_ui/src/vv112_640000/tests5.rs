use crate::vv112_640000::m5::*;
#[test]
fn filter_switch() { assert!(!item_filter(true,Some((0x28,false,false,false)),0,false)); assert!(item_filter(true,Some((0x28,false,false,false)),3,false)); assert!(item_filter(true,None,0,false)); assert!(!item_filter(true,None,3,false)); }
#[test]
fn compare_names() { assert_eq!(sort_entry_compare(None,Some(("a",1.0,false))),1); assert_eq!(sort_entry_compare(Some(("a",2.0,false)),Some(("a",1.0,false))),-1); assert_eq!(sort_entry_compare(Some(("a",1.0,true)),Some(("a",1.0,false))),-1); }
#[test]
fn stackable() { let mut l=Vec::new(); assert!(selection_stackable(Some((0x28,0.0,50.0,2,0)),&[],&mut l)); assert!(!selection_stackable(Some((0x18,0.0,50.0,1,0)),&[],&mut l)); }
#[test]
fn meter_width() { let mut l=Vec::new(); meter_tile_width(true,true,0.5,0,1,100,10,0,&mut l); assert!(l.iter().any(|s| s.contains("set_trait(4017,50"))); }
