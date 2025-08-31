use dioxus::prelude::*;
use std::collections::HashMap;

/// Hook para manejar animaciones y transiciones de manera profesional
pub fn use_animations() -> UseAnimationsState {
    let mut animation_states = use_signal(HashMap::<String, AnimationState>::new());

    let trigger_animation = move |key: &str, animation_type: AnimationType| {
        let mut states = animation_states.write();
        states.insert(key.to_string(), AnimationState {
            animation_type: animation_type.clone(),
            is_active: true,
            timestamp: js_sys::Date::now(),
        });

        // Auto-remover después de la duración de la animación
        let duration = match animation_type {
            AnimationType::SlideInUp => 600,
            AnimationType::FadeInScale => 400,
            AnimationType::Pulse => 2000,
            AnimationType::Bounce => 800,
            AnimationType::Shake => 500,
        };

        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(duration).await;
            let mut states = animation_states.write();
            if let Some(state) = states.get_mut(key) {
                state.is_active = false;
            }
        });
    };

    let get_animation_class = move |key: &str| -> String {
        let states = animation_states.read();
        if let Some(state) = states.get(key) {
            if state.is_active {
                match state.animation_type {
                    AnimationType::SlideInUp => "animate-slide-in-up",
                    AnimationType::FadeInScale => "animate-fade-in-scale",
                    AnimationType::Pulse => "animate-pulse-notification",
                    AnimationType::Bounce => "animate-bounce",
                    AnimationType::Shake => "animate-shake",
                }.to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        }
    };

    UseAnimationsState {
        trigger_animation: Callback::new(trigger_animation),
        get_animation_class: Callback::new(get_animation_class),
    }
}

#[derive(Clone, Debug)]
pub struct UseAnimationsState {
    pub trigger_animation: Callback<(String, AnimationType)>,
    pub get_animation_class: Callback<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnimationType {
    SlideInUp,
    FadeInScale,
    Pulse,
    Bounce,
    Shake,
}

#[derive(Clone, Debug)]
struct AnimationState {
    animation_type: AnimationType,
    is_active: bool,
    timestamp: f64,
}

/// Hook para manejar microinteracciones
pub fn use_micro_interactions() -> UseMicroInteractionsState {
    let mut ripple_states = use_signal(HashMap::<String, bool>::new());
    let mut hover_states = use_signal(HashMap::<String, bool>::new());

    let trigger_ripple = move |key: &str| {
        let mut states = ripple_states.write();
        states.insert(key.to_string(), true);

        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(600).await;
            let mut states = ripple_states.write();
            states.insert(key.to_string(), false);
        });
    };

    let set_hover = move |key: &str, is_hovering: bool| {
        let mut states = hover_states.write();
        states.insert(key.to_string(), is_hovering);
    };

    let has_ripple = move |key: &str| -> bool {
        ripple_states.read().get(key).copied().unwrap_or(false)
    };

    let is_hovering = move |key: &str| -> bool {
        hover_states.read().get(key).copied().unwrap_or(false)
    };

    UseMicroInteractionsState {
        trigger_ripple: Callback::new(trigger_ripple),
        set_hover: Callback::new(set_hover),
        has_ripple: Callback::new(has_ripple),
        is_hovering: Callback::new(is_hovering),
    }
}

#[derive(Clone, Debug)]
pub struct UseMicroInteractionsState {
    pub trigger_ripple: Callback<String>,
    pub set_hover: Callback<(String, bool)>,
    pub has_ripple: Callback<String, bool>,
    pub is_hovering: Callback<String, bool>,
}

/// Hook para feedback visual inteligente
pub fn use_feedback() -> UseFeedbackState {
    let mut feedback_queue = use_signal(Vec::<FeedbackMessage>::new());

    let show_feedback = move |message: &str, feedback_type: FeedbackType, duration: Option<u32>| {
        let duration = duration.unwrap_or(3000);
        let feedback = FeedbackMessage {
            id: js_sys::Date::now().to_string(),
            message: message.to_string(),
            feedback_type,
            timestamp: js_sys::Date::now(),
        };

        let mut queue = feedback_queue.write();
        queue.push(feedback.clone());

        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(duration).await;
            let mut queue = feedback_queue.write();
            queue.retain(|f| f.id != feedback.id);
        });
    };

    let get_active_feedbacks = move || -> Vec<FeedbackMessage> {
        feedback_queue.read().clone()
    };

    UseFeedbackState {
        show_feedback: Callback::new(show_feedback),
        get_active_feedbacks: Callback::new(get_active_feedbacks),
    }
}

#[derive(Clone, Debug)]
pub struct UseFeedbackState {
    pub show_feedback: Callback<(String, FeedbackType, Option<u32>)>,
    pub get_active_feedbacks: Callback<(), Vec<FeedbackMessage>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeedbackType {
    Success,
    Error,
    Warning,
    Info,
    Loading,
}

#[derive(Clone, Debug)]
pub struct FeedbackMessage {
    pub id: String,
    pub message: String,
    pub feedback_type: FeedbackType,
    pub timestamp: f64,
}
