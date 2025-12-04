use crate::model::route_rule::RouteRule;
use std::io;
use std::io::Error;

pub trait RuleRepo {
    fn save_all(&self, data: &Vec<RouteRule>) -> Result<(), RepoError>;

    fn load_all(&self) -> Result<Vec<RouteRule>, Error>;
    fn new() -> Self;
}

pub struct JsonFileRuleRepo {
    rule_path: String,
}

impl RuleRepo for JsonFileRuleRepo {

    fn new() -> Self {
        JsonFileRuleRepo {
            rule_path: "./rules.json".to_string(),
        }
    }

    fn save_all(&self, data: &Vec<RouteRule>) -> Result<(), RepoError> {
        let json = serde_json::to_string_pretty(&data)?; // serde_json::Error 会自动转换为 RepoError
        std::fs::write(self.rule_path.as_str(), json)?;             // io::Error 会自动转换为 RepoError
        Ok(())
    }

    fn load_all(&self) -> Result<Vec<RouteRule>, Error> {
        let exist = std::fs::exists(self.rule_path.as_str());
        if !(exist?) {
            self.save_all(&Vec::new()).expect("TODO: panic message");
        }
        let rules_str = std::fs::read_to_string(self.rule_path.as_str())?;
        tracing::info!("Loading rules {}", rules_str);
        let data = serde_json::from_str(rules_str.as_str())?;
        Ok(data)
    }
}

#[derive(Debug)]
pub enum RepoError {
    Io(io::Error),
    Serde(serde_json::Error),
}

impl From<io::Error> for RepoError {
    fn from(err: io::Error) -> RepoError {
        RepoError::Io(err)
    }
}

impl From<serde_json::Error> for RepoError {
    fn from(err: serde_json::Error) -> RepoError {
        RepoError::Serde(err)
    }
}