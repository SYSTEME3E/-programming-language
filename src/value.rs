
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    String(String),
    Bool(bool),
    Array(Vec<Value>),
    Null,
}

impl Value {
    pub fn display(&self) -> String {
        match self {
            Value::Number(n) => {
                if *n == 0.0 {
                    // Évite d'afficher "-0".
                    "0".to_string()
                } else {
                    // Rust affiche les entiers sans ".0", quelle que soit leur taille.
                    n.to_string()
                }
            }
            Value::String(s) => s.clone(),
            Value::Bool(b) => b.to_string(),
            Value::Array(items) => {
                let values: Vec<String> =
                    items.iter().map(|v| v.display()).collect();
                format!("[{}]", values.join(", "))
            }
            Value::Null => "null".to_string(),
        }
    }

    pub fn as_number(&self) -> Result<f64, String> {
        match self {
            Value::Number(n) => Ok(*n),
            _ => Err("Expected a number".into()),
        }
    }

    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            Value::Bool(b) => Ok(*b),
            _ => Err("Expected true or false".into()),
        }
    }
}
