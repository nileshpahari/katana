pub struct ResponseState {
    pub status: Option<u16>,
    pub reason_phrase: Option<String>,
    pub duration_ms: u128,
    pub size_bytes: usize,
    pub headers: Vec<(String, String)>,
    pub body: String,
}
