fn is_slug(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !value.starts_with('-')
        && !value.ends_with('-')
}

fn main() {
    let value = std::env::args().nth(1).unwrap_or_default();
    println!("{}", is_slug(&value));
}

#[cfg(test)]
mod tests {
    use super::is_slug;

    #[test]
    fn validates_slug() {
        assert!(is_slug("rust-cli-123"));
        assert!(!is_slug("Rust CLI"));
    }
}
