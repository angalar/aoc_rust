pub struct BucketQueue<T> {
    buckets: Vec<Vec<T>>,
    mask: usize,
    cursor: usize,
    current_dist: usize,
    len: usize,
}

impl<T> BucketQueue<T> {
    pub fn new(max_delta: usize) -> Self {
        let cap = (max_delta + 1).next_power_of_two();
        Self {
            buckets: (0..cap).map(|_| Vec::new()).collect(),
            mask: cap - 1,
            cursor: 0,
            current_dist: 0,
            len: 0,
        }
    }

    #[inline]
    pub fn push(&mut self, dist: usize, item: T) {
        debug_assert!(
            dist >= self.current_dist,
            "dist {dist} < current_dist {}",
            self.current_dist
        );
        debug_assert!(
            dist - self.current_dist <= self.mask,
            "dist delta {} exceeds bucket capacity {}",
            dist - self.current_dist,
            self.mask + 1
        );

        self.buckets[dist & self.mask].push(item);
        self.len += 1;
    }

    #[inline]
    pub fn pop(&mut self) -> Option<(usize, T)> {
        if self.len == 0 {
            return None;
        }

        while self.buckets[self.cursor].is_empty() {
            self.cursor = (self.cursor + 1) & self.mask;
            self.current_dist += 1;
        }

        self.len -= 1;
        let item = self.buckets[self.cursor].pop().unwrap();
        Some((self.current_dist, item))
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
        self.cursor = 0;
        self.current_dist = 0;
        self.len = 0;
    }
}
