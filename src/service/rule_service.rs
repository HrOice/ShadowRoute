use std::sync::Arc;
use once_cell::sync::Lazy;
use crate::env::EnvPool;
use crate::model::route_rule::RouteRule;
use crate::repo::rule_repo::{JsonFileRuleRepo, RuleRepo};

pub struct RuleService {
    repo: Option<JsonFileRuleRepo>,
    data: Vec<RouteRule>,
}

impl RuleService {
    pub fn new(repo: JsonFileRuleRepo) -> RuleService {
        RuleService {
            data: repo.load_all().unwrap(),
            repo: Some(repo),
        }
    }

    pub fn new_empty() -> RuleService {
        RuleService {
            data: Vec::new(),
            repo: None
        }
    }

    pub fn instance() -> Arc<RuleService> {
        static INSTANCE: Lazy<Arc<RuleService>> = Lazy::new(|| {
            std::panic::catch_unwind(|| {
                let repo = JsonFileRuleRepo::new();
                Arc::new(RuleService::new(repo))
            }).unwrap_or_else(|_| Arc::new(RuleService::new_empty()))
        });
        INSTANCE.clone()
    }

    pub fn get_data(&self) -> &Vec<RouteRule> {
        &self.data
    }

    pub fn save_data(&mut self, data: Vec<RouteRule>) {
        if let Some(rep) = &self.repo {
            rep.save_all(&data).expect("TODO: panic message");
        }
        self.data = data;
    }

    pub fn parse_env(& self, env_pool: Arc<EnvPool>) -> Vec<RouteRule> {
        self.data.iter().map(|rule| {
            let original_host = env_pool.get_with_express_for_current_env(rule.original_host.as_str());
            let original_port = env_pool.get_with_express_for_current_env(rule.original_port.to_string().as_str()).parse::<u16>()
                .unwrap_or(rule.original_port.clone());
            let forward_host = env_pool.get_with_express_for_current_env(rule.forward_host.as_str());
            let forward_port = env_pool.get_with_express_for_current_env(rule.forward_port.to_string().as_str()).parse::<u16>()
                .unwrap_or(rule.forward_port.clone());
            RouteRule {
                name: rule.name.clone(),
                origin_url_pattern: rule.origin_url_pattern.clone(),
                original_host,
                original_port,
                forward_host,
                forward_port,
                open: rule.open,
            }
        }).collect()
    }
}