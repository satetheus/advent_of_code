use std::collections::{HashMap, HashSet};
use utils::{GetItemExt, process_file};

fn main() {
    if let Some(input) = process_file("2026", "9") {
        let mut board: Vec<Vec<char>> = input.iter().map(|n| n.chars().collect()).collect();

        fill_traces(&mut board);

        let time = count_board(&board);
        println!("{time}");
    }
}

#[allow(clippy::indexing_slicing)]
fn fill_traces(board: &mut [Vec<char>]) {
    // allowing indexing because I can't find a better way to update 2d vec
    // items
    let mut change_count = 1;

    while change_count != 0 {
        change_count = 0;

        for i in 0..board.len() {
            for j in 0..board.first().unwrap_or(&vec![]).len() {
                if board[i][j] != '.' {
                    continue;
                }
                let new_val = conform(board, i, j);

                if new_val == '.' {
                    continue;
                }

                board[i][j] = new_val;
                change_count += 1;
            }
        }
    }
}

fn conform(board: &[Vec<char>], x: usize, y: usize) -> char {
    let mut pos_syms = HashSet::from(['|', '-', 'F', '7', 'L', 'J']);
    let ref_table = HashMap::from([
        ("blocks left", vec!['|', '7', 'J', '#']),
        ("conect left", vec!['-', 'F', 'L']),
        ("blocks right", vec!['|', 'F', 'L', '#']),
        ("conect right", vec!['-', '7', 'J']),
        ("blocks top", vec!['-', 'L', 'J', '#']),
        ("conect top", vec!['|', '7', 'F']),
        ("blocks bottom", vec!['-', '7', 'F', '#']),
        ("conect bottom", vec!['|', 'L', 'J']),
    ]);

    let neighbors = [
        (x.saturating_add(1), y, 'b'),
        (x, y.saturating_add(1), 'r'),
        (x.checked_sub(1).unwrap_or(usize::MAX), y, 't'),
        (x, y.checked_sub(1).unwrap_or(usize::MAX), 'l'),
    ];
    for (nx, ny, pos) in neighbors {
        match (board.get_item(ny, nx).unwrap_or(&'#'), pos) {
            (sym, 'l') => {
                if ref_table
                    .get("blocks left")
                    .unwrap_or(&vec![])
                    .contains(sym)
                {
                    pos_syms.remove(&'-');
                    pos_syms.remove(&'J');
                    pos_syms.remove(&'7');
                } else if ref_table
                    .get("conect left")
                    .unwrap_or(&vec![])
                    .contains(sym)
                {
                    pos_syms.remove(&'F');
                    pos_syms.remove(&'|');
                    pos_syms.remove(&'L');
                }
            }
            (sym, 'r') => {
                if ref_table
                    .get("blocks right")
                    .unwrap_or(&vec![])
                    .contains(sym)
                {
                    pos_syms.remove(&'F');
                    pos_syms.remove(&'-');
                    pos_syms.remove(&'L');
                } else if ref_table
                    .get("conect right")
                    .unwrap_or(&vec![])
                    .contains(sym)
                {
                    pos_syms.remove(&'|');
                    pos_syms.remove(&'J');
                    pos_syms.remove(&'7');
                }
            }
            (sym, 't') => {
                if ref_table.get("blocks top").unwrap_or(&vec![]).contains(sym) {
                    pos_syms.remove(&'|');
                    pos_syms.remove(&'J');
                    pos_syms.remove(&'L');
                } else if ref_table.get("conect top").unwrap_or(&vec![]).contains(sym) {
                    pos_syms.remove(&'-');
                    pos_syms.remove(&'F');
                    pos_syms.remove(&'7');
                }
            }
            (sym, 'b') => {
                if ref_table
                    .get("blocks bottom")
                    .unwrap_or(&vec![])
                    .contains(sym)
                {
                    pos_syms.remove(&'F');
                    pos_syms.remove(&'|');
                    pos_syms.remove(&'7');
                } else if ref_table
                    .get("conect bottom")
                    .unwrap_or(&vec![])
                    .contains(sym)
                {
                    pos_syms.remove(&'-');
                    pos_syms.remove(&'J');
                    pos_syms.remove(&'L');
                }
            }
            _ => (),
        }
    }

    if pos_syms.len() == 1 {
        return pos_syms.drain().next().unwrap_or('.');
    }

    '.'
}

fn count_board(board: &[Vec<char>]) -> i64 {
    let mut board_count = 0;
    for (y, line) in board.iter().enumerate() {
        for (x, spot) in line.iter().enumerate() {
            let raw_count = match spot {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            board_count += raw_count * (1 + y + 1000 * x);
            dbg!(&board_count);
        }
    }

    board_count.try_into().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fill_traces() {
        let mut board1 = vec![
            vec!['.', '.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.'],
            vec!['F', '.', '.', '.', 'F', '.'],
            vec!['L', '.', '.', '7', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '#', '.', '.'],
        ];
        let expected1 = vec![
            vec!['F', '-', '7', '#', 'F', '7'],
            vec!['L', '.', '.', '.', '.', '.'],
            vec!['F', '.', '.', 'J', 'F', '.'],
            vec!['L', '.', '.', '7', '.', '.'],
            vec!['F', '.', '.', '.', '.', '.'],
            vec!['L', '-', 'J', '#', 'L', 'J'],
        ];
        fill_traces(&mut board1);
        assert_eq!(board1, expected1);

        let mut board2 = vec![
            vec!['.', '.', '.', '.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '|', '.', 'F', '.', '.', '|', '.', '.', '.'],
            vec!['.', '.', '|', '.', '.', '.', '.', '-', '.', '.'],
            vec!['.', '.', '.', 'L', '.', 'F', '-', '.', '.', 'J'],
            vec!['L', '.', '.', '.', '#', '.', '.', '.', '-', '.'],
            vec!['.', '.', '.', '.', '.', '-', '.', '.', '.', '|'],
            vec!['.', '.', '7', '#', 'L', '.', '.', '|', '.', '.'],
            vec!['|', '.', '.', '.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '|', '|', '.', '.', '-', '.', '-', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.', '.', '.', '.'],
        ];
        let expected2 = vec![
            vec!['F', '7', 'F', '-', '.', '.', '.', '.', '.', '7'],
            vec!['|', '|', '|', 'F', '.', '.', '|', 'L', '.', '.'],
            vec!['.', '.', '|', '|', 'F', 'J', 'L', '-', '.', '.'],
            vec!['.', '.', '.', 'L', 'J', 'F', '-', '.', '.', 'J'],
            vec!['L', '.', '.', '7', '#', 'L', '.', '.', '-', '7'],
            vec!['F', '.', '.', 'J', 'F', '-', '.', 'F', '7', '|'],
            vec!['|', 'F', '7', '#', 'L', '.', '.', '|', '|', '|'],
            vec!['|', '|', '|', 'F', '.', '.', '.', 'J', 'L', 'J'],
            vec!['|', '|', '|', '|', '.', '.', '-', '-', '-', '7'],
            vec!['L', 'J', 'L', 'J', 'L', '-', '-', '-', '-', 'J'],
        ];
        fill_traces(&mut board2);
        assert_eq!(board2, expected2);
    }

    #[test]
    fn test_count_board() {
        let board = vec![
            vec!['F', '-', '7'],
            vec!['|', '#', '|'],
            vec!['L', '-', 'J'],
        ];
        assert_eq!(count_board(&board), 50104);

        let board2 = vec![
            vec!['F', '7', 'F', '-', '.', '.', '.', '.', '.', '7'],
            vec!['|', '|', '|', 'F', '.', '.', '|', 'L', '.', '.'],
            vec!['.', '.', '|', '|', 'F', 'J', 'L', '-', '.', '.'],
            vec!['.', '.', '.', 'L', 'J', 'F', '-', '.', '.', 'J'],
            vec!['L', '.', '.', '7', '#', 'L', '.', '.', '-', '7'],
            vec!['F', '.', '.', 'J', 'F', '-', '.', 'F', '7', '|'],
            vec!['|', 'F', '7', '#', 'L', '.', '.', '|', '|', '|'],
            vec!['|', '|', '|', 'F', '.', '.', '.', 'J', 'L', 'J'],
            vec!['|', '|', '|', '|', '.', '.', '-', '-', '-', '7'],
            vec!['L', 'J', 'L', 'J', 'L', '-', '-', '-', '-', 'J'],
        ];
        assert_eq!(count_board(&board2), 1_853_455);
    }

    #[test]
    fn test_conform() {
        let board = vec![
            vec!['F', '-', '.'],
            vec!['|', '#', '|'],
            vec!['L', '-', 'J'],
        ];
        assert_eq!(conform(&board, 0, 2), '7');
    }
}
