use once_cell::sync::Lazy;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

// Ventana por defecto: 15 minutos
const WINDOW_MINUTES: i64 = 15;
const MAX_BUCKETS: usize = 60;

#[derive(Clone, Debug)]
struct Bucket {
    minute_epoch: i64, // UNIX epoch en minutos
    counts: HashMap<String, u64>,
}

static METRICS: Lazy<Mutex<VecDeque<Bucket>>> = Lazy::new(|| Mutex::new(VecDeque::with_capacity(MAX_BUCKETS)));

fn now_minute() -> i64 { (chrono::Utc::now().timestamp()) / 60 }

pub fn record(event: &str) {
    let mut guard = METRICS.lock().unwrap();
    let minute = now_minute();
    if let Some(back) = guard.back_mut() {
        if back.minute_epoch == minute {
            *back.counts.entry(event.to_string()).or_insert(0) += 1;
        } else {
            // Nueva cubeta
            let mut counts = HashMap::new();
            counts.insert(event.to_string(), 1);
            guard.push_back(Bucket { minute_epoch: minute, counts });
        }
    } else {
        let mut counts = HashMap::new();
        counts.insert(event.to_string(), 1);
        guard.push_back(Bucket { minute_epoch: minute, counts });
    }
    // Recortar por tamaño y ventana
    while guard.len() > MAX_BUCKETS { guard.pop_front(); }
    let min_allowed = minute - WINDOW_MINUTES;
    while let Some(front) = guard.front() {
        if front.minute_epoch < min_allowed { guard.pop_front(); } else { break; }
    }
}

pub fn snapshot(window_minutes: Option<i64>) -> serde_json::Value {
    let window = window_minutes.unwrap_or(WINDOW_MINUTES);
    let min_epoch = now_minute() - window;
    let guard = METRICS.lock().unwrap();
    let mut agg: HashMap<String, u64> = HashMap::new();
    for b in guard.iter() {
        if b.minute_epoch >= min_epoch {
            for (k, v) in b.counts.iter() {
                *agg.entry(k.clone()).or_insert(0) += v;
            }
        }
    }
    serde_json::json!({
        "window_minutes": window,
        "counts": agg,
    })
}


