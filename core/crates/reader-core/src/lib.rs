pub fn hello() -> &'static str {
    "你好，世界"
}

#[cfg(test)]
mod tests {
    #[test]
    fn hello_greets_in_chinese() {
        assert_eq!(super::hello(), "你好，世界");
    }
}
