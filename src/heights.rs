/// Fenwick tree of estimated heights, corrected as rows enter the viewport.
#[derive(Default)]
pub struct Heights {
    values: Vec<f32>,
    sums: Vec<f32>,
}
impl Heights {
    pub fn new(values: Vec<f32>) -> Self {
        let mut sums = vec![0.; values.len() + 1];
        for (i, &value) in values.iter().enumerate() {
            let k = i + 1;
            sums[k] += value;
            let next = k + k.isolate_lowest_one();
            if next < sums.len() {
                sums[next] += sums[k]
            }
        }
        Self { values, sums }
    }
    pub fn set(&mut self, row: usize, value: f32) {
        let delta = value - self.values[row];
        self.values[row] = value;
        let mut i = row + 1;
        while i < self.sums.len() {
            self.sums[i] += delta;
            i += i.isolate_lowest_one();
        }
    }
    pub fn top(&self, row: usize) -> f32 {
        let mut y = 0.;
        let mut i = row.min(self.values.len());
        while i > 0 {
            y += self.sums[i];
            i &= i - 1
        }
        y
    }
    pub fn at(&self, y: f32) -> usize {
        let mut sum = 0.;
        let mut i = 0;
        let mut step = self.values.len().next_power_of_two();
        while step > 0 {
            let k = i + step;
            if k < self.sums.len() && sum + self.sums[k] <= y.max(0.) {
                i = k;
                sum += self.sums[k];
            }
            step >>= 1;
        }
        i.min(self.values.len().saturating_sub(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_above_anchor() {
        let mut h = Heights::new(vec![30.; 10001]);
        h.set(7, 241.);
        h.set(8, 0.);
        assert_eq!(h.at(451.), 9);
        assert_eq!(h.at(h.top(9715)), 9715);
        assert_eq!(h.top(9715), 9715. * 30. + 181.);
    }
}
