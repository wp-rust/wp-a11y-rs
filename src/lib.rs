use regex::Regex;

pub struct A11yAuditor;

impl A11yAuditor {
    pub fn new() -> Self {
        Self
    }

    pub fn audit_html(&self, html: &str) -> Vec<String> {
        let mut issues = Vec::new();

        // Check for <img> without alt=
        let img_re = Regex::new(r"(?i)<img\b[^>]*>").unwrap();
        for cap in img_re.captures_iter(html) {
            let img_tag = &cap[0];
            if !img_tag.to_lowercase().contains("alt=") {
                issues.push(format!("Found <img> tag without 'alt' attribute: {}", img_tag));
            }
        }

        // Check for <a> without href or aria-label
        let a_re = Regex::new(r"(?i)<a\b[^>]*>").unwrap();
        for cap in a_re.captures_iter(html) {
            let a_tag = &cap[0];
            let has_href = a_tag.to_lowercase().contains("href=");
            let has_aria_label = a_tag.to_lowercase().contains("aria-label=");
            
            if !has_href && !has_aria_label {
                issues.push(format!("Found <a> tag without 'href' or 'aria-label' attribute: {}", a_tag));
            }
        }

        issues
    }
}

impl Default for A11yAuditor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_html() {
        let auditor = A11yAuditor::new();
        let bad_html = r#"
            <div>
                <img src="test.jpg">
                <img src="good.jpg" alt="A good image">
                <a>Click here</a>
                <a href="https://example.com">Link</a>
                <a aria-label="Button">Action</a>
            </div>
        "#;

        let issues = auditor.audit_html(bad_html);
        assert_eq!(issues.len(), 2);
        assert!(issues[0].contains("without 'alt' attribute"));
        assert!(issues[1].contains("without 'href' or 'aria-label' attribute"));
    }
}
