use std::collections::BTreeMap;

pub enum Method {
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
    HEAD,
}

impl Method {
    pub fn from_str(s: &str) -> Method {
        match s.to_uppercase().as_str() {
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "PATCH" => Method::PATCH,
            "DELETE" => Method::DELETE,
            "HEAD" => Method::HEAD,
            _ => Method::GET,
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            Method::GET => "GET",
            Method::POST => "POST",
            Method::PUT => "PUT",
            Method::PATCH => "PATCH",
            Method::DELETE => "DELETE",
            Method::HEAD => "HEAD",
        }
    }

    pub fn as_reqwest_method(&self) -> reqwest::Method {
        match self {
            Self::GET => reqwest::Method::GET,
            Self::POST => reqwest::Method::POST,
            Method::PUT => reqwest::Method::PUT,
            Method::PATCH => reqwest::Method::PATCH,
            Method::DELETE => reqwest::Method::DELETE,
            Method::HEAD => reqwest::Method::HEAD,
        }
    }
}

pub struct Request {
    pub name: String,
    pub method: Method,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub body: Option<String>,
}

pub struct RequestDraft {
    pub method: String,
    pub url: String,
    pub headers_text: String, // NOTE: probably should be a Vec<(String, String)>, but not sure
    pub body_text: String,
}

impl Request {
    pub fn headers_as_text(&self) -> String {
        self.headers
            .iter()
            .map(|(key, value)| format!("{key}: {value}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn headers_from_text(text: &str) -> BTreeMap<String, String> {
        text.lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    return None;
                }

                let (name, value) = trimmed.split_once(':')?;
                Some((name.trim().to_string(), value.trim().to_string()))
            })
            .collect()
    }
}

impl RequestDraft {
    pub fn from_request(request: &Request) -> Self {
        Self {
            method: request.method.as_str().to_string(),
            url: request.url.clone(),
            headers_text: request.headers_as_text(),
            body_text: request.body.clone().unwrap_or_default(),
        }
    }

    pub fn as_request(&self, name: impl Into<String>) -> Request {
        Request {
            name: name.into(),
            method: Method::from_str(&self.method),
            url: self.url.clone(),
            headers: Request::headers_from_text(&self.headers_text),
            body: (!self.body_text.trim().is_empty()).then(|| self.body_text.clone()),
        }
    }
}
