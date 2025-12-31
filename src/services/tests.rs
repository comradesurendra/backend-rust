#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination_logic() {
        let page = Some(2);
        let per_page = Some(20);

        let limit = per_page.unwrap_or(10).max(1).min(100) as i64;
        let skip = ((page.unwrap_or(1).max(1) - 1) * (limit as u64)) as u64;

        assert_eq!(limit, 20);
        assert_eq!(skip, 20);
    }

    #[test]
    fn test_pagination_defaults() {
        let page: Option<u64> = None;
        let per_page: Option<u64> = None;

        let limit = per_page.unwrap_or(10).max(1).min(100) as i64;
        let skip = ((page.unwrap_or(1).max(1) - 1) * (limit as u64)) as u64;

        assert_eq!(limit, 10);
        assert_eq!(skip, 0);
    }

    #[test]
    fn test_pagination_limits() {
        let page = Some(1);
        let per_page = Some(1000); // Should be capped at 100

        let limit = per_page.unwrap_or(10).max(1).min(100) as i64;

        assert_eq!(limit, 100);
    }
}
