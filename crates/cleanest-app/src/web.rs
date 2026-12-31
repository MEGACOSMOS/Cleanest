//! Addresses of web pages.

/// The page with what a search engine knows about something.
pub fn search(text: &str) -> String {
    let mut address = "https://www.google.com/search?q=".to_string();
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                address.push(byte as char);
            }
            b' ' => address.push('+'),
            _ => address.push_str(&format!("%{byte:02X}")),
        }
    }
    address
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_cannot_change_the_address() {
        let query = |text| search(text).split_once("?q=").unwrap().1.to_string();
        assert_eq!(query("Moss & Stone 1.4"), "Moss+%26+Stone+1.4");
        assert_eq!(query("C++ \"x\" #1"), "C%2B%2B+%22x%22+%231");
        assert_eq!(query("Estúdio 音"), "Est%C3%BAdio+%E9%9F%B3");
    }
}
