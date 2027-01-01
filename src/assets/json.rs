//! Reading and writing JSON files that people can edit.
use serde_json::Value;

/// Bytes as hexadecimal pairs.
pub fn hex(bytes: &[u8]) -> String {
    let pairs: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
    pairs.join(" ")
}
/// Hexadecimal pairs. Spaces and slashes may separate them.
pub fn parse_hex(text: &str) -> Result<Vec<u8>, String> {
    text.split([' ', '/'])
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            u8::from_str_radix(pair, 16)
                .map_err(|_| format!("expected hexadecimal bytes, got \"{pair}\""))
        })
        .collect()
}

/// Lists of plain values stay on one line, or wrap. Everything else nests.
pub fn write(value: &Value) -> String {
    let mut out = String::new();
    put(&mut out, value, 0);
    out.push('\n');
    out
}
fn put(out: &mut String, value: &Value, depth: usize) {
    const WIDTH: usize = 100;
    let indent = |out: &mut String, depth: usize| {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    };
    let inline = value.to_string().replace(",", ", ").replace("\":", "\": ");
    let plain = |v: &Value| !v.is_array() && !v.is_object();
    let short = inline.len() + 2 * depth < WIDTH;
    match value {
        Value::Array(items) if items.iter().all(plain) && !short => {
            out.push('[');
            let mut column = WIDTH;
            for (i, item) in items.iter().enumerate() {
                let text = item.to_string();
                if column + text.len() + 2 > WIDTH {
                    indent(out, depth + 1);
                    column = 2 * depth + 2;
                } else {
                    out.push(' ');
                }
                out.push_str(&text);
                column += text.len() + 2;
                if i + 1 < items.len() {
                    out.push(',');
                }
            }
            indent(out, depth);
            out.push(']');
        }
        Value::Array(items) if !short => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                indent(out, depth + 1);
                put(out, item, depth + 1);
                if i + 1 < items.len() {
                    out.push(',');
                }
            }
            indent(out, depth);
            out.push(']');
        }
        Value::Object(items) if depth == 0 || !short => {
            out.push('{');
            for (i, (key, item)) in items.iter().enumerate() {
                indent(out, depth + 1);
                out.push_str(&format!("{}: ", Value::from(key.as_str())));
                put(out, item, depth + 1);
                if i + 1 < items.len() {
                    out.push(',');
                }
            }
            indent(out, depth);
            out.push('}');
        }
        Value::String(_) => out.push_str(&value.to_string()),
        _ => out.push_str(&inline),
    }
}

/// A value and its place in the file, for error messages.
#[derive(Clone)]
pub struct Node<'a> {
    value: &'a Value,
    place: String,
}
impl<'a> Node<'a> {
    pub fn new(value: &'a Value) -> Self {
        let place = String::new();
        Self { value, place }
    }
    pub fn error(&self, what: impl std::fmt::Display) -> String {
        match &self.place[..] {
            "" => what.to_string(),
            place => format!("{}: {what}", place.trim_start_matches('.')),
        }
    }
    pub fn find(&self, key: &str) -> Option<Node<'a>> {
        let place = format!("{}.{key}", self.place);
        let value = self.value.get(key)?;
        Some(Node { value, place })
    }
    pub fn get(&self, key: &str) -> Result<Node<'a>, String> {
        self.find(key)
            .ok_or_else(|| self.error(format!("\"{key}\" is missing")))
    }
    pub fn list(&self) -> Result<Vec<Node<'a>>, String> {
        let items = self.value.as_array();
        let items = items.ok_or_else(|| self.error("expected a list"))?;
        let node = |(i, value)| Node {
            value,
            place: format!("{}[{i}]", self.place),
        };
        Ok(items.iter().enumerate().map(node).collect())
    }
    pub fn is_null(&self) -> bool {
        self.value.is_null()
    }
    pub fn text(&self) -> Result<&'a str, String> {
        let text = self.value.as_str();
        text.ok_or_else(|| self.error("expected text"))
    }
    /// A whole number that fits the field. Map editors may write 16 as 16.0.
    pub fn number<T: TryFrom<i64>>(&self) -> Result<T, String> {
        let float = self.value.as_f64().filter(|v| v.fract() == 0.);
        let number = self.value.as_i64().or(float.map(|v| v as i64));
        number
            .and_then(|n| T::try_from(n).ok())
            .ok_or_else(|| self.error(format!("{} does not fit here", self.value)))
    }
    pub fn decimal(&self) -> Result<f64, String> {
        let number = self.value.as_f64();
        number.ok_or_else(|| self.error("expected a number"))
    }
    pub fn numbers<T: TryFrom<i64>>(&self) -> Result<Vec<T>, String> {
        self.list()?.iter().map(Node::number).collect()
    }
    pub fn array<T: TryFrom<i64>, const N: usize>(&self) -> Result<[T; N], String> {
        self.fixed(self.numbers()?)
    }
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        parse_hex(self.text()?).map_err(|e| self.error(e))
    }
    pub fn byte_array<const N: usize>(&self) -> Result<[u8; N], String> {
        self.fixed(self.bytes()?)
    }
    /// Rows of bytes, one text for each.
    pub fn rows(&self) -> Result<Vec<u8>, String> {
        let rows: Result<Vec<_>, _> = self.list()?.iter().map(Node::bytes).collect();
        Ok(rows?.concat())
    }
    pub fn fixed<T, const N: usize>(&self, values: Vec<T>) -> Result<[T; N], String> {
        let count = values.len();
        let array = values.try_into();
        array.map_err(|_| self.error(format!("expected {N} values, got {count}")))
    }
}
