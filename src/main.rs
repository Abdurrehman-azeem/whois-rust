use std::io;

// You may note that the strings in ALLOWED TLDS are reversed this is to reduce one additional
// string reversal.
// .com = moc. .org = gro.
const ALLOWED_TLDS: [&str; 2] = ["moc.", "gro."];

fn main() {
    let mut url = String::new();
    get_user_input(&mut url);
}

fn get_user_input(url: &mut String) {
    println!("Please enter a url.");
    io::stdin()
        .read_line(url)
        .expect("Error encountered reading user input.");
    *url = url.trim().to_string();
    println!("{:?} checking url", url);
    if is_domain_allowed(url) {
        println!("Domain is allowed.");
    } else {
        println!("Domain is not allowed");
    }
}

fn is_domain_allowed(url: &String) -> bool {
    // reverse string.
    // go upto the first . you can find.
    // the string slice you make that is less than .
    let reversed_url: String = url.chars().rev().collect();
    let mut extracted_tld: String = String::new();

    for (idx, c) in reversed_url.chars().enumerate() {
        if c == '.' {
            extracted_tld = reversed_url[..idx+1].to_string();
        }
    }


    for tld in ALLOWED_TLDS.iter() {
        println!("{:?} {:?} {}", extracted_tld, tld, extracted_tld == *tld);
        if extracted_tld == *tld {
            return true
        }
    }
    false
}
