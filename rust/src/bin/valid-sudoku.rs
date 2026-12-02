// http://neetcode.io/problems/valid-sudoku/question?list=neetcode150

use std::collections::{HashSet};

fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
    let mut lines: Vec<HashSet<char>> = vec![HashSet::new(); 9];
    let mut cols: Vec<HashSet<char>> = vec![HashSet::new(); 9];
    let mut subgrid: Vec<Vec<HashSet<char>>> = vec![vec![HashSet::new(); 3]; 3];

    for i in 0..9 {
        for j in 0..9 {
            let c: char = board[i][j];

            if c == '.' {
                continue;
            }

            if !lines[i].insert(c) {
                return false;
            }

            if !cols[j].insert(c) {
                return false;
            }

            let sub_i = i / 3;
            let sub_j = j / 3;

            if !subgrid[sub_i][sub_j].insert(c) {
                return false;
            }
        }
    }

    true
}

fn main () {
    // let board: Vec<Vec<char>> = vec![ // true 
    // vec!['1','2','.','.','3','.','.','.','.'], //0
    // vec!['4','.','.','5','.','.','.','.','.'], //1
    // vec!['.','9','8','.','.','.','.','.','3'], //2
    // vec!['5','.','.','.','6','.','.','.','4'], //3
    // vec!['.','.','.','8','.','3','.','.','5'], //4
    // vec!['7','.','.','.','2','.','.','.','6'], //5
    // vec!['.','.','.','.','.','.','2','.','.'], //6
    // vec!['.','.','.','4','1','9','.','.','8'], //7
    // vec!['.','.','.','.','8','.','.','7','9']  //8
    // ];
    
    // false
    // let board: Vec<Vec<char>> = vec![
    //     vec!['1','2','.','.','3','.','.','.','.'],
    //     vec!['4','.','.','5','.','.','.','.','.'],
    //     vec!['.','9','1','.','.','.','.','.','3'],
    //     vec!['5','.','.','.','6','.','.','.','4'],
    //     vec!['.','.','.','8','.','3','.','.','5'],
    //     vec!['7','.','.','.','2','.','.','.','6'],
    //     vec!['.','.','.','.','.','.','2','.','.'],
    //     vec!['.','.','.','4','1','9','.','.','8'],
    //     vec!['.','.','.','.','8','.','.','7','9']
    // ];

    let board = vec![
        vec!['.','.','4','.','.','.','6','3','.'],
        vec!['.','.','.','.','.','.','.','.','.'],
        vec!['5','.','.','.','.','.','.','9','.'],
        vec!['.','.','.','5','6','.','.','.','.'],
        vec!['4','.','3','.','.','.','.','.','1'],
        vec!['.','.','.','7','.','.','.','.','.'],
        vec!['.','.','.','5','.','.','.','.','.'],
        vec!['.','.','.','.','.','.','.','.','.'],
        vec!['.','.','.','.','.','.','.','.','.'],
    ];

    let output: bool = is_valid_sudoku(board);

    println!("output: {}", output);
}