fn sol(nums: Vec<i32>) -> i32 {
    // Return len of biggest incremental sorted subsequence inside an array (vector) of integers
    // we will check if curr < next and add one to curr
    // if this fails we will set curr to 0
    // curr > max_len we replace it
    // This is called a sliding window
    let mut max_len = 0;
    let mut curr = 0;

    for i in 0..nums.len() {
        let next = nums.get(i + 1).unwrap_or_else(|| &nums[i]);
        if nums[i] < *next {
            curr += 1;
        } else {
            curr = 0
        }
        if curr > max_len {
            max_len = curr;
        }
    }

    max_len + 1
}

fn main() {
    let set_1 = vec![2, 2, 2, 2, 2];

    let set_2 = vec![1, 3, 5, 7];

    let set_3 = vec![1, 3, 5, 4, 7];

    let set_4 = vec![1, 3, 5, 4, 2, 3, 4, 5];

    let a = sol(set_1.clone());
    let b = sol(set_2.clone());
    let c = sol(set_3.clone());
    let d = sol(set_4.clone());

    assert!(a == 1, "Counter A is {a}, {:?}", set_1);
    assert!(b == 4, "Counter B is {b}, {:?}", set_2);
    assert!(c == 3, "Counter C is {c}, {:?}", set_3);
    assert!(d == 4, "Counter D is {d}, {:?}", set_4);
}
