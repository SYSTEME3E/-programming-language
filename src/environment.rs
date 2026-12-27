
use std::collections::HashMap;
use crate::value::Value;

#[derive(Clone)]
struct Variable {
    value: Value,
    mutable: bool,
}

/// Portées locales mises de côté pendant un appel de fonction.
pub struct CallerScopes(Vec<HashMap<String, Variable>>);

pub struct Environment {
    scopes: Vec<HashMap<String, Variable>>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    /// Masque les portées locales de l'appelant : seule la portée globale
    /// reste visible, plus une nouvelle portée pour la fonction.
    pub fn enter_function(&mut self) -> CallerScopes {
        let hidden = self.scopes.split_off(1);
        self.scopes.push(HashMap::new());
        CallerScopes(hidden)
    }

    /// Supprime les portées de la fonction et rétablit celles de l'appelant.
    pub fn leave_function(&mut self, caller: CallerScopes) {
        self.scopes.truncate(1);
        self.scopes.extend(caller.0);
    }

    pub fn declare(
        &mut self,
        name: String,
        value: Value,
        mutable: bool,
    ) -> Result<(), String> {
        let scope = self.scopes.last_mut().unwrap();

        if scope.contains_key(&name) {
            return Err(format!("Variable already declared: {name}"));
        }

        scope.insert(name, Variable { value, mutable });
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<Value, String> {
        for scope in self.scopes.iter().rev() {
            if let Some(variable) = scope.get(name) {
                return Ok(variable.value.clone());
            }
        }

        Err(format!("Unknown variable: {name}"))
    }

    pub fn assign(&mut self, name: &str, value: Value) -> Result<(), String> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(variable) = scope.get_mut(name) {
                if !variable.mutable {
                    return Err(format!("Cannot modify immutable variable: {name}"));
                }

                variable.value = value;
                return Ok(());
            }
        }

        Err(format!("Unknown variable: {name}"))
    }

    pub fn assign_index(
        &mut self,
        name: &str,
        index: usize,
        value: Value,
    ) -> Result<(), String> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(variable) = scope.get_mut(name) {
                if !variable.mutable {
                    return Err(format!("Cannot modify immutable variable: {name}"));
                }

                match &mut variable.value {
                    Value::Array(items) => {
                        if index >= items.len() {
                            return Err(format!("Array index out of bounds: {index}"));
                        }

                        items[index] = value;
                        return Ok(());
                    }
                    _ => return Err(format!("{name} is not an array")),
                }
            }
        }

        Err(format!("Unknown variable: {name}"))
    }
}

