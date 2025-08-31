use std::time::Instant;

pub fn trace<F, T>(label: &str, mut op: F) -> T
where
    F: FnMut() -> T,
{
    if std::env::var("TRACE_SQL").unwrap_or_default() != "1" {
        return op();
    }
    let start = Instant::now();
    let result = op();
    let elapsed_ms = start.elapsed().as_millis();
    // No exponer parámetros; sólo etiqueta y timing
    log::info!(target: "sql_trace", "label={} elapsed_ms={}", label, elapsed_ms);
    result
}


