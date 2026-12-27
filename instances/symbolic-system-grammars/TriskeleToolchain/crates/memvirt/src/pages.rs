// memvirt/src/pages.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Array of words cut into shared pages. Cloning it copies one pointer; writing to a clone
//! copies the list of pages once, then each page written.
use std::{fmt, ops::{Index, IndexMut}, sync::Arc};

pub(crate) type Page = [i64; 64];

#[derive(Clone)]
pub(crate) struct Pages {
    list: Arc<Vec<Arc<Page>>>,
    len: usize,
}

impl Pages {
    pub fn new(data: &[i64]) -> Self {
        let page = |c: &[i64]| Arc::new(std::array::from_fn(|i| c.get(i).copied().unwrap_or(0)));
        Pages { list: Arc::new(data.chunks(64).map(page).collect()), len: data.len() }
    }
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn count(&self) -> usize {
        self.list.len()
    }
    #[inline(always)]
    pub fn get(&self, i: usize) -> Option<i64> {
        if i >= self.len {
            return None;
        }
        Some(self.list[i / 64][i % 64])
    }
    /// `i` must be in bounds: the caller has checked it.
    #[inline(always)]
    pub fn set(&mut self, i: usize, v: i64) {
        debug_assert!(i < self.len);
        Arc::make_mut(&mut Arc::make_mut(&mut self.list)[i / 64])[i % 64] = v;
    }
    /// True if nothing was written since one was cloned from the other.
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.list, &other.list)
    }
    pub fn same_page(&self, other: &Self, p: usize) -> bool {
        Arc::ptr_eq(&self.list[p], &other.list[p])
    }
    pub fn page(&self, p: usize) -> &Page {
        &self.list[p]
    }
    pub fn set_page(&mut self, p: usize, page: Page) {
        Arc::make_mut(&mut self.list)[p] = Arc::new(page);
    }
    pub fn take_page(&mut self, from: &Self, p: usize) {
        Arc::make_mut(&mut self.list)[p] = from.list[p].clone();
    }
    pub fn view(&self) -> View<'_> {
        View { pages: &self.list, len: self.len }
    }
    pub fn edit(&mut self) -> Edit<'_> {
        Edit { len: self.len, pages: Arc::make_mut(&mut self.list).iter_mut().map(Arc::make_mut).collect() }
    }
}

/// Read access to a whole object.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pages: &'a [Arc<Page>],
    len: usize,
}

impl<'a> View<'a> {
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// The words in order, by slices of up to 64. The fast way to read them all.
    pub fn chunks(self) -> impl Iterator<Item = &'a [i64]> {
        self.pages.iter().enumerate().map(move |(p, page)| &page[..(self.len - p * 64).min(64)])
    }
    pub fn iter(self) -> impl Iterator<Item = &'a i64> {
        self.chunks().flatten()
    }
    pub fn to_vec(self) -> Vec<i64> {
        self.iter().copied().collect()
    }
}

impl Index<usize> for View<'_> {
    type Output = i64;
    fn index(&self, i: usize) -> &i64 {
        assert!(i < self.len, "index {i} out of {}", self.len);
        &self.pages[i / 64][i % 64]
    }
}
impl PartialEq for View<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}
impl<const N: usize> PartialEq<[i64; N]> for View<'_> {
    fn eq(&self, other: &[i64; N]) -> bool {
        self.len == N && self.iter().eq(other)
    }
}
impl fmt::Debug for View<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Write access to a whole object.
pub struct Edit<'a> {
    pages: Vec<&'a mut Page>,
    len: usize,
}

impl Index<usize> for Edit<'_> {
    type Output = i64;
    #[inline(always)]
    fn index(&self, i: usize) -> &i64 {
        assert!(i < self.len, "index {i} out of {}", self.len);
        &self.pages[i / 64][i % 64]
    }
}
impl IndexMut<usize> for Edit<'_> {
    #[inline(always)]
    fn index_mut(&mut self, i: usize) -> &mut i64 {
        assert!(i < self.len, "index {i} out of {}", self.len);
        &mut self.pages[i / 64][i % 64]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_write_copies_one_page() {
        let a = Pages::new(&[0; 200]);
        let mut b = a.clone();
        assert!(a.same(&b));
        b.set(70, 5);
        assert_eq!((0..4).map(|p| a.same_page(&b, p)).collect::<Vec<_>>(), [true, false, true, true]);
        assert_eq!((a.get(70), b.get(70), b.get(200)), (Some(0), Some(5), None));
    }
}
