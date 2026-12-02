// https://neetcode.io/problems/products-of-array-discluding-self/question?list=neetcode150

// works, solves the problem, but is O(n²), so is useless :/
// fn product_except_self(nums: Vec<i32>) -> Vec<i32> { 
//     let mut aux: Vec<i32> = Vec::new();

//     for (i, _) in nums.clone().iter().enumerate() {
//         let mut acc: i32 = 1;

//         for (j, l) in nums.clone().iter().enumerate() {
//             if i == j {
//                 continue;
//             }

//             acc *= l;
//         }

//         aux.push(acc);
//     }

//     aux
// }

// ! important
// handling the left-right *products and right-left products
// [a, b, c, d] 

fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
    let mut aux: Vec<i32> = Vec::new();
    
    let mut prods_acc: i32 = 1;
    
    // prefix
    for n in nums.clone() {
        aux.push(prods_acc);
        prods_acc *= n;
    }
    
    prods_acc = 1;
    
    // postfix
    for (idx, n) in nums.clone().iter().enumerate().rev() {
        aux[idx] *= prods_acc;
        prods_acc *= n;
    }

    aux
}

fn main() {
    let nums: Vec<i32> = vec![1,2,4,6]; // [48, 24, 12, 8]
    // let nums: Vec<i32> = vec![-1,0,1,2,3];
    let output = product_except_self(nums);

    println!("{:?}", output);
}