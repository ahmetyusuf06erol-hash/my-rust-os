pub enum JsonToken {
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    String,
    Number,
    Colon,
    Comma,
    Other,
}

pub fn classify_byte(byte: u8) -> JsonToken {
    match byte {
        b'{' => JsonToken::LBrace,
        b'}' => JsonToken::RBrace,
        b'[' => JsonToken::LBracket,
        b']' => JsonToken::RBracket,
        b':' => JsonToken::Colon,
        b',' => JsonToken::Comma,
        b'"' => JsonToken::String,
        b'0'..=b'9' | b'-' | b'.' => JsonToken::Number,
        _ => JsonToken::Other,
    }
}

impl JsonToken {
    pub fn is_separator(&self) -> bool {
        matches!(self, JsonToken::LBrace | JsonToken::RBrace | JsonToken::LBracket | JsonToken::RBracket | JsonToken::Colon | JsonToken::Comma)
    }

    pub fn is_value(&self) -> bool {
        matches!(self, JsonToken::String | JsonToken::Number)
    }
}
