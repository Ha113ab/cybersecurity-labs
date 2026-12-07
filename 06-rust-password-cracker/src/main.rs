use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;
use sha2::{Sha256, Digest};

fn read_wordlist(filename: &str) -> std::io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();

    for line in reader.lines() {
        if let Ok(text) = line {
            lines.push(text);
        }
    }

    Ok(lines)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Need to provide a hash");
        println!("Like: cargo run abc123...");
        return;
    }

    let hash_to_find = &args[1];

    if hash_to_find.len() != 64 {
        println!("Hash should be 64 characters");
        return;
    }

    println!("Looking for: {}", hash_to_find);
    println!("Loading passwords...");

    let start = Instant::now();
    let passwords = match read_wordlist("rockyou.txt") {
        Ok(passwords) => passwords,
        Err(e) => {
            println!("Error: {}", e);
            return;
        }
    };

    println!("Loaded {} passwords", passwords.len());

    let num_cores = num_cpus::get();
    println!("Using {} threads", num_cores);

    let shared_hash = Arc::new(hash_to_find.clone());
    let shared_passwords = Arc::new(passwords);
    let result = Arc::new(Mutex::new(None));

    let mut threads = Vec::new();
    let passwords_per_thread = shared_passwords.len() / num_cores;

    for thread_id in 0..num_cores {
        let hash_clone = Arc::clone(&shared_hash);
        let passwords_clone = Arc::clone(&shared_passwords);
        let result_clone = Arc::clone(&result);

        let handle = thread::spawn(move || {
            let start_index = thread_id * passwords_per_thread;
            let end_index = if thread_id == num_cores - 1 {
                passwords_clone.len()
            } else {
                (thread_id + 1) * passwords_per_thread
            };

            if result_clone.lock().unwrap().is_some() {
                return;
            }

            for i in start_index..end_index {
                if result_clone.lock().unwrap().is_some() {
                    return;
                }

                let pwd = &passwords_clone[i];
                let hash_bytes = Sha256::digest(pwd.as_bytes());
                let hash_string = format!("{:x}", hash_bytes);

                if hash_string == *hash_clone {
                    let mut found = result_clone.lock().unwrap();
                    *found = Some((pwd.clone(), i + 1));
                    break;
                }
            }
        });

        threads.push(handle);
    }

    for t in threads {
        t.join().unwrap();
    }

    let total_time = start.elapsed();
    let final_result = result.lock().unwrap().take();

    match final_result {
        Some((found_password, position)) => {
            println!("FOUND IT!");
            println!("Password: {}", found_password);
            println!("Position: {}", position);
            println!("Time: {:.2?}", total_time);
        }
        None => {
            println!("Not found");
            println!("Searched {} passwords", shared_passwords.len());
            println!("Time: {:.2?}", total_time);
        }
    }
}
