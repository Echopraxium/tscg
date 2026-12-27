// trs/examples/tree_rc.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! programs/tree.trs in ordinary Rust, the usual way: Rc down, Weak up, RefCell to modify.
use std::{cell::RefCell, rc::{Rc, Weak}};

type Link = Option<Rc<RefCell<Node>>>;
struct Node { key: i64, parent: Option<Weak<RefCell<Node>>>, left: Link, right: Link }
struct Tree { root: Link, count: i64 }

fn insert(tree: &mut Tree, key: i64) {
    let (mut parent, mut at): (Link, Link) = (None, tree.root.clone());
    while let Some(n) = at {
        let k = n.borrow().key;
        if k == key { return; }
        at = if key < k { n.borrow().left.clone() } else { n.borrow().right.clone() };
        parent = Some(n);
    }
    let new = Some(Rc::new(RefCell::new(Node { key, parent: parent.as_ref().map(Rc::downgrade), left: None, right: None })));
    tree.count += 1;
    match parent {
        Some(p) => { let mut p = p.borrow_mut(); if key < p.key { p.left = new } else { p.right = new } }
        None => tree.root = new,
    }
}
fn leftmost(mut n: Rc<RefCell<Node>>) -> Rc<RefCell<Node>> {
    loop {
        let l = n.borrow().left.clone();
        match l { Some(l) => n = l, None => return n }
    }
}
fn next(from: &Rc<RefCell<Node>>) -> Link {
    if let Some(r) = from.borrow().right.clone() { return Some(leftmost(r)); }
    let mut child = from.clone();
    loop {
        let p = child.borrow().parent.as_ref().and_then(Weak::upgrade)?;
        if p.borrow().left.as_ref().is_some_and(|l| Rc::ptr_eq(l, &child)) { return Some(p); }
        child = p;
    }
}
fn main() {
    let mut tree = Tree { root: None, count: 0 };
    let mut x = 12345i64;
    for _ in 0..50000 { x = (x * 1103515245 + 12345) % 2147483648; insert(&mut tree, x / 65536); }
    println!("nodes {}", tree.count);
    let mut check = 0;
    for _ in 0..100 {
        let mut previous = -1;
        let mut at = tree.root.clone().map(leftmost);
        while let Some(n) = at {
            let key = n.borrow().key;
            if key <= previous { println!("out of order"); }
            previous = key;
            check = (check * 31 + key) % 1000003;
            at = next(&n);
        }
    }
    println!("check {check}");
}
