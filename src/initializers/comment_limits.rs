use axum::{Extension, Router};
use loco_rs::{
    app::{AppContext, Initializer},
    Result,
};
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone, Default)]
pub struct CommentLimits(Arc<Mutex<HashMap<IpAddr, (Instant, u32)>>>);

impl CommentLimits {
    #[must_use]
    pub fn allow(&self, ip: IpAddr) -> bool {
        let Ok(mut entries) = self.0.lock() else {
            return false;
        };
        let now = Instant::now();
        entries.retain(|_, (start, _)| now.duration_since(*start) < Duration::from_secs(60));
        // A full map refuses new clients rather than evicting live limits.
        if entries.len() >= 4096 && !entries.contains_key(&ip) {
            return false;
        }
        let (_, count) = entries.entry(ip).or_insert((now, 0));
        if *count >= 5 {
            return false;
        }
        *count += 1;
        true
    }
}

pub struct CommentLimitsInitializer;
#[async_trait::async_trait]
impl Initializer for CommentLimitsInitializer {
    fn name(&self) -> String {
        "comment-limits".into()
    }
    async fn after_routes(&self, router: Router, _ctx: &AppContext) -> Result<Router> {
        Ok(router.layer(Extension(CommentLimits::default())))
    }
}
