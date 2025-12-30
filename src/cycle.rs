type Turn = u32;

#[derive(Debug, Clone)]
pub struct Cycle {
    values: Vec<usize>,
    current: usize,
    turn: Turn,
}

impl Iterator for Cycle {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        let c = self.current as usize;
        let mut next = c + 1;
        let max_next = self.values.len() - 1 as usize;
        if next > max_next {
            next = 0
        }
        self.current = next;

        // select item
        let item = *self.values.get(self.current).expect("out-of-bounds index");

        // update turn
        self.turn += 1;

        // return item
        Some(item)
    }
}

impl Cycle {
    // Create generator that cycles over values from range 0..n
    pub fn new(n_values: usize) -> Self {
        let values = (0..n_values).collect();
        // initialized with start position so that next value will be the first value
        Self {
            values,
            current: n_values - 1,
            turn: 0,
        }
    }

    pub fn turn(&self) -> Turn {
        self.turn
    }
}