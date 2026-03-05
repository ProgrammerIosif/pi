use colored::*;
use std::fs::File;
use std::io::{self, BufReader, Read, Write};

fn clear_console() {
    print!("\x1B[2J\x1B[H");
    std::io::stdout().flush().unwrap();
}

fn get_user_input() -> String {
    clear_console();
    let mut input = String::new();

    print!("Write π: ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.trim().to_string()
}

fn get_pi(count: usize) -> String {
    let file = File::open("pi.txt").expect("Cannot open pi.txt");
    let mut reader = BufReader::new(file);

    let mut buffer = String::new();
    reader
        .read_to_string(&mut buffer)
        .expect("Failed to read file");

    buffer.chars().take(count).collect()
}

fn align(user: &str, pi: &str) -> Vec<String> {
    let u: Vec<char> = user.chars().collect();
    let p: Vec<char> = pi.chars().collect();

    let m = u.len();
    let n = p.len();

    let mut dp = vec![vec![0; n + 1]; m + 1];

    for (i, row) in dp.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate() {
        *cell = j;
    }

    for i in 1..=m {
        for j in 1..=n {
            let cost = if u[i - 1] == p[j - 1] { 0 } else { 1 };

            dp[i][j] = *[dp[i - 1][j] + 1, dp[i][j - 1] + 1, dp[i - 1][j - 1] + cost]
                .iter()
                .min()
                .unwrap();
        }
    }

    let mut i = m;
    let mut j = n;
    let mut result = Vec::new();

    while i > 0 || j > 0 {
        if i > 0 && j > 0 && u[i - 1] == p[j - 1] {
            result.push(u[i - 1].to_string());
            i -= 1;
            j -= 1;
        } else if i > 0 && j > 0 && dp[i][j] == dp[i - 1][j - 1] + 1 {
            result.push(format!("({}->{})", u[i - 1], p[j - 1]));
            i -= 1;
            j -= 1;
        } else if i > 0 && dp[i][j] == dp[i - 1][j] + 1 {
            result.push(format!("(-{})", u[i - 1]));
            i -= 1;
        } else {
            result.push(format!("(+{})", p[j - 1]));
            j -= 1;
        }
    }

    result.reverse();
    result
}

fn display_result(result: Vec<String>) {
    let correct_length = result
        .iter()
        .take_while(|step| !step.starts_with('('))
        .count()
        - 2;

    for step in result {
        if step.starts_with('(') {
            print!("{}", step.red());
        } else {
            print!("{}", step.blue());
        }
    }
    println!(
        "{}",
        format!(
            "\nfirst {} digits are correct",
            correct_length.to_string().bold()
        )
        .yellow()
    );
}

fn main() {
    let user = get_user_input();
    let pi = get_pi(user.len() + 5);
    let result = align(&user, &pi);
    display_result(result);
}
