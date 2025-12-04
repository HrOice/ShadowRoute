use std::sync::Arc;
use crate::env::EnvPool;
use arc_swap::ArcSwap;
use crate::model::route_rule::RouteRule;

pub struct AppContext {
    pub env_pool: ArcSwap<EnvPool>,
    pub rule_service: Arc<crate::service::rule_service::RuleService>,
    pub rules: ArcSwap<Vec<RouteRule>>,
}