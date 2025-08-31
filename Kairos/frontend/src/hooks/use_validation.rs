use std::collections::HashMap;
use crate::hooks::use_i18n;
use crate::i18n::translations::get_translation;

#[derive(Clone, Default)]
pub struct ValidationRule {
    pub required: bool,
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub email: bool,
    pub numeric: bool,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    pub custom: Option<fn(&str) -> bool>,
}



impl ValidationRule {
    pub fn required() -> Self {
        Self {
            required: true,
            ..Default::default()
        }
    }
    
    pub fn email() -> Self {
        Self {
            email: true,
            required: true,
            ..Default::default()
        }
    }
    
    pub fn min_length(min: usize) -> Self {
        Self {
            min_length: Some(min),
            ..Default::default()
        }
    }
    
    pub fn numeric() -> Self {
        Self {
            numeric: true,
            ..Default::default()
        }
    }
    
    pub fn range(min: f64, max: f64) -> Self {
        Self {
            numeric: true,
            min_value: Some(min),
            max_value: Some(max),
            ..Default::default()
        }
    }
}

pub fn use_validation() -> impl Fn(HashMap<String, (String, ValidationRule)>) -> HashMap<String, String> {
    let lang = use_i18n();
    
    move |fields| {
        let mut errors = HashMap::new();
        
        for (field_name, (value, rule)) in fields {
            let trimmed_value = value.trim();
            
            // Required validation
            if rule.required && trimmed_value.is_empty() {
                let msg = get_translation(lang(), "validation.required")
                    .replace("{field}", &get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())));
                errors.insert(field_name.clone(), msg);
                continue;
            }
            
            // Skip other validations if field is empty (and not required)
            if trimmed_value.is_empty() {
                continue;
            }
            
            // Email validation
            if rule.email && (!trimmed_value.contains('@') || !trimmed_value.contains('.')) {
                let msg = get_translation(lang(), "validation.email")
                    .replace("{field}", &get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())));
                errors.insert(field_name.clone(), msg);
            }
            
            // Numeric validation
            if rule.numeric && trimmed_value.parse::<f64>().is_err() {
                let msg = get_translation(lang(), "validation.numeric")
                    .replace("{field}", &get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())));
                errors.insert(field_name.clone(), msg);
                continue; // Skip other numeric validations if not a number
            }
            
            // Min length validation
            if let Some(min) = rule.min_length {
                if trimmed_value.len() < min {
                    let msg = get_translation(lang(), "validation.min_length")
                        .replace("{field}", &get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())))
                        .replace("{min}", &min.to_string());
                    errors.insert(field_name.clone(), msg);
                }
            }
            
            // Max length validation
            if let Some(max) = rule.max_length {
                if trimmed_value.len() > max {
                    let msg = get_translation(lang(), "validation.max_length")
                        .replace("{field}", &get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())))
                        .replace("{max}", &max.to_string());
                    errors.insert(field_name.clone(), msg);
                }
            }
            
            // Numeric range validations
            if rule.numeric {
                if let Ok(num_value) = trimmed_value.parse::<f64>() {
                    if let Some(min) = rule.min_value {
                        if num_value < min {
                            let msg = get_translation(lang(), "validation.min_value")
                                .replace("{field}", &get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())))
                                .replace("{min}", &min.to_string());
                            errors.insert(field_name.clone(), msg);
                        }
                    }
                    
                    if let Some(max) = rule.max_value {
                        if num_value > max {
                            let msg = get_translation(lang(), "validation.max_value")
                                .replace("{field}", &get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())))
                                .replace("{max}", &max.to_string());
                            errors.insert(field_name.clone(), msg);
                        }
                    }
                }
            }
            
            // Custom validation
            if let Some(custom_fn) = rule.custom {
                if !custom_fn(trimmed_value) {
                    let msg = format!("{} no es válido", get_translation(lang(), &format!("fields.{}", field_name.to_lowercase())));
                    errors.insert(field_name.clone(), msg);
                }
            }
        }
        
        errors
    }
}
