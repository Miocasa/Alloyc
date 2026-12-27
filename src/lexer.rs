pub struct Lexer<'a> {
    content: &'a String,
    pos: usize,
}
pub struct Token {
    pub pos: usize,
    pub len: usize,
}
impl<'a> Lexer<'a> {
    pub fn new(content: &'a String) -> Lexer<'a> {
        Lexer { content, pos: 0 }
    }
    pub fn slice_string(&mut self) -> Vec<Token> {
        let mut tokens: Vec<Token> = vec![];
        let mut token_pos: usize = 0;

        let bytes = self.content.as_bytes();
        while self.pos < bytes.len() {
            if bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            } else {
                token_pos = self.pos;
                while self.pos < bytes.len() {
                    if bytes[self.pos].is_ascii_whitespace() {
                        tokens.push(Token {
                            pos: token_pos,
                            len: self.pos - token_pos,
                        });
                        break;
                    }
                    self.pos += 1;
                }
            }
        }
        tokens
    }
}
