// trs/examples/list_box.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! programs/list.trs in ordinary Rust, with Box: here the borrow checker costs nothing to run.
struct Node { value: i64, next: Option<Box<Node>> }

fn main() {
    let mut list: Option<Box<Node>> = None;
    for value in 0..100000 { list = Some(Box::new(Node { value, next: list.take() })); }
    let mut total = 0;
    for _ in 0..200 {
        let (mut done, mut at) = (None, list.take());
        while let Some(mut n) = at { at = n.next.take(); n.next = done; done = Some(n); }
        list = done;
        total += sum(&list);
    }
    println!("total {total}");
    if let Some(first) = &mut list {
        let (mut last, mut i) = (first, 1);
        while last.next.is_some() {
            if i % 3 == 0 { let n = last.next.take().unwrap(); last.next = n.next; } else { last = last.next.as_mut().unwrap(); }
            i += 1;
        }
    }
    println!("after removal {}", sum(&list));
    std::mem::forget(list); // dropping a long Box list recurses, and overflows the stack
}
fn sum(list: &Option<Box<Node>>) -> i64 {
    let (mut s, mut at) = (0, list);
    while let Some(n) = at { s += n.value; at = &n.next; }
    s
}
