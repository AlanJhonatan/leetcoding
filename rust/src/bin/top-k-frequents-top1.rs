
fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
    let mut histo: Vec<(i32, i32)> = vec![(0i32, 0i32); 2001];

    for n in nums.into_iter() {
        let idx_translaction = (n + 1000) as usize;
        histo[idx_translaction] = (n, histo[idx_translaction].1 + 1);
    }

    histo.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    let sol: Vec<i32> = histo.into_iter().take(k as usize).map(|h| h.0).collect();

    sol
}

fn main() {
    let nums: Vec<i32> = vec![1, 2, 2, 2, 3, 3, 3, 3];
    let k: i32 = 2;

    let output = top_k_frequent(nums, k);

    println!("{:#?}", output);
}