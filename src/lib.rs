//! feba의 핵심 로직. `main.rs`는 이 라이브러리를 호출하는 얇은 진입점이다.

/// 인사말을 만든다.
pub fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_includes_name() {
        assert_eq!(greeting("feba"), "Hello, feba!");
    }
}
