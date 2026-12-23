use std::io::{self, Write};

fn main() {
    let mut board = [' '; 9];
    let mut current_player = 'X';
    let mut moves = 0;

    println!("Welcome to Tic-Tac-Toe!");
    println!("Player 1: X, Player 2: O");
    println!("Enter a number 1-9 to place your mark:");
    print_board(&board);

    loop {
        let position = get_move(current_player);
        if board[position] != ' ' {
            println!("That spot is already taken. Try again.");
            continue;
        }
        board[position] = current_player;
        moves += 1;
        print_board(&board);

        if check_win(&board, current_player) {
            println!("Player {} wins!", current_player);
            break;
        } else if moves == 9 {
            println!("It's a draw!");
            break;
        }

        current_player = if current_player == 'X' { 'O' } else { 'X' };
    }
}

fn print_board(board: &[char; 9]) {
    println!();
    for i in 0..3 {
        println!(" {} | {} | {} ", board[i*3], board[i*3+1], board[i*3+2]);
        if i < 2 {
            println!("---+---+---");
        }
    }
    println!();
}

fn get_move(player: char) -> usize {
    loop {
        print!("Player {}, enter position (1-9): ", player);
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        match input.trim().parse::<usize>() {
            Ok(n) if n >= 1 && n <= 9 => return n - 1,
            _ => println!("Invalid input. Please enter a number between 1 and 9."),
        }
    }
}

fn check_win(board: &[char; 9], player: char) -> bool {
    // Check rows
    for i in 0..3 {
        if board[i*3] == player && board[i*3+1] == player && board[i*3+2] == player {
            return true;
        }
    }
    // Check columns
    for i in 0..3 {
        if board[i] == player && board[i+3] == player && board[i+6] == player {
            return true;
        }
    }
    // Check diagonals
    if board[0] == player && board[4] == player && board[8] == player {
        return true;
    }
    if board[2] == player && board[4] == player && board[6] == player {
        return true;
    }
    false
}
