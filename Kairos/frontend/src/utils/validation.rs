// std::collections::HashMap removido - no se usa
use kairos_common::Language;
use crate::i18n::translations::get_translation;

#[derive(Clone, PartialEq, Debug)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
    pub code: String,
}

impl ValidationError {
    pub fn new(field: &str, message: &str, code: &str) -> Self {
        Self {
            field: field.to_string(),
            message: message.to_string(),
            code: code.to_string(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct ValidationResult {
    pub errors: Vec<ValidationError>,
    pub is_valid: bool,
}

impl ValidationResult {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            is_valid: true,
        }
    }
    
    pub fn add_error(&mut self, error: ValidationError) {
        self.errors.push(error);
        self.is_valid = false;
    }
    
    pub fn has_field_error(&self, field: &str) -> bool {
        self.errors.iter().any(|e| e.field == field)
    }
    
    pub fn get_field_error(&self, field: &str) -> Option<&ValidationError> {
        self.errors.iter().find(|e| e.field == field)
    }
    
    pub fn get_field_errors(&self, field: &str) -> Vec<&ValidationError> {
        self.errors.iter().filter(|e| e.field == field).collect()
    }
    
    pub fn merge(&mut self, other: ValidationResult) {
        self.errors.extend(other.errors);
        if !other.is_valid {
            self.is_valid = false;
        }
    }
}

impl Default for ValidationResult {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Validator {
    lang: Language,
}

impl Validator {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }
    
    // Validaciones básicas
    pub fn required(&self, value: &str, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if value.trim().is_empty() {
            let message = get_translation(self.lang, "validation.required")
                .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)));
            result.add_error(ValidationError::new(field, &message, "required"));
        }
        result
    }
    
    pub fn min_length(&self, value: &str, min: usize, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if value.len() < min {
            let message = get_translation(self.lang, "validation.min_length")
                .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)))
                .replace("{min}", &min.to_string());
            result.add_error(ValidationError::new(field, &message, "min_length"));
        }
        result
    }
    
    pub fn max_length(&self, value: &str, max: usize, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if value.len() > max {
            let message = get_translation(self.lang, "validation.max_length")
                .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)))
                .replace("{max}", &max.to_string());
            result.add_error(ValidationError::new(field, &message, "max_length"));
        }
        result
    }
    
    pub fn email(&self, value: &str, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if !value.trim().is_empty() && !is_valid_email(value) {
            let message = get_translation(self.lang, "validation.email")
                .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)));
            result.add_error(ValidationError::new(field, &message, "email"));
        }
        result
    }
    
    pub fn numeric(&self, value: &str, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if !value.trim().is_empty() && value.parse::<f64>().is_err() {
            let message = get_translation(self.lang, "validation.numeric")
                .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)));
            result.add_error(ValidationError::new(field, &message, "numeric"));
        }
        result
    }
    
    pub fn min_value(&self, value: &str, min: f64, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if let Ok(num) = value.parse::<f64>() {
            if num < min {
                let message = get_translation(self.lang, "validation.min_value")
                    .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)))
                    .replace("{min}", &min.to_string());
                result.add_error(ValidationError::new(field, &message, "min_value"));
            }
        }
        result
    }
    
    pub fn max_value(&self, value: &str, max: f64, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if let Ok(num) = value.parse::<f64>() {
            if num > max {
                let message = get_translation(self.lang, "validation.max_value")
                    .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)))
                    .replace("{max}", &max.to_string());
                result.add_error(ValidationError::new(field, &message, "max_value"));
            }
        }
        result
    }
    
    pub fn date_format(&self, value: &str, field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if !value.trim().is_empty() && !is_valid_date(value) {
            let message = get_translation(self.lang, "validation.date_format")
                .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)));
            result.add_error(ValidationError::new(field, &message, "date_format"));
        }
        result
    }
    
    pub fn one_of(&self, value: &str, options: &[&str], field: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        if !value.trim().is_empty() && !options.contains(&value) {
            let message = get_translation(self.lang, "validation.one_of")
                .replace("{field}", &get_translation(self.lang, &format!("fields.{}", field)))
                .replace("{options}", &options.join(", "));
            result.add_error(ValidationError::new(field, &message, "one_of"));
        }
        result
    }
}

// Funciones de validación auxiliares
fn is_valid_email(email: &str) -> bool {
    let email = email.trim();
    // Validación básica de email
    email.contains('@') && 
    email.len() > 3 && 
    !email.starts_with('@') && 
    !email.ends_with('@') &&
    email.chars().filter(|&c| c == '@').count() == 1
}

fn is_valid_date(date: &str) -> bool {
    // Validar formato ISO (YYYY-MM-DD o YYYY-MM-DDTHH:MM:SS)
    if date.len() < 10 {
        return false;
    }
    
    // Intentar parsear la fecha
    use chrono::{NaiveDate, NaiveDateTime};
    
    // Formato YYYY-MM-DD
    if date.len() == 10 {
        return NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok();
    }
    
    // Formato ISO completo
    NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M:%S").is_ok() ||
    NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M:%SZ").is_ok() ||
    NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M:%S%.fZ").is_ok()
}

// Builder pattern para validaciones complejas
pub struct FormValidator {
    validator: Validator,
    result: ValidationResult,
}

impl FormValidator {
    pub fn new(lang: Language) -> Self {
        Self {
            validator: Validator::new(lang),
            result: ValidationResult::new(),
        }
    }
    
    pub fn field(self, field: &str, value: &str) -> FieldValidator {
        FieldValidator {
            form_validator: self,
            field: field.to_string(),
            value: value.to_string(),
        }
    }
    
    pub fn finish(self) -> ValidationResult {
        self.result
    }
}

pub struct FieldValidator {
    form_validator: FormValidator,
    field: String,
    value: String,
}

impl FieldValidator {
    pub fn required(mut self) -> Self {
        let result = self.form_validator.validator.required(&self.value, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn min_length(mut self, min: usize) -> Self {
        let result = self.form_validator.validator.min_length(&self.value, min, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn max_length(mut self, max: usize) -> Self {
        let result = self.form_validator.validator.max_length(&self.value, max, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn email(mut self) -> Self {
        let result = self.form_validator.validator.email(&self.value, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn numeric(mut self) -> Self {
        let result = self.form_validator.validator.numeric(&self.value, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn min_value(mut self, min: f64) -> Self {
        let result = self.form_validator.validator.min_value(&self.value, min, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn max_value(mut self, max: f64) -> Self {
        let result = self.form_validator.validator.max_value(&self.value, max, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn date_format(mut self) -> Self {
        let result = self.form_validator.validator.date_format(&self.value, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn one_of(mut self, options: &[&str]) -> Self {
        let result = self.form_validator.validator.one_of(&self.value, options, &self.field);
        self.form_validator.result.merge(result);
        self
    }
    
    pub fn and(self) -> FormValidator {
        self.form_validator
    }
    
    pub fn finish(self) -> ValidationResult {
        self.form_validator.result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_required_validation() {
        let validator = Validator::new(Language::English);
        let result = validator.required("", "email");
        assert!(!result.is_valid);
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].code, "required");
    }

    #[test]
    fn test_email_validation() {
        let validator = Validator::new(Language::English);
        assert!(validator.email("test@example.com", "email").is_valid);
        assert!(!validator.email("invalid-email", "email").is_valid);
        assert!(!validator.email("@example.com", "email").is_valid);
    }

    #[test]
    fn test_form_validator_builder() {
        let result = FormValidator::new(Language::English)
            .field("email", "test@example.com")
            .required()
            .email()
            .and()
            .field("age", "25")
            .required()
            .numeric()
            .min_value(18.0)
            .finish();
        
        assert!(result.is_valid);
    }
}
