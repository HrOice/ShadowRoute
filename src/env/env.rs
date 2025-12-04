// [env 环境 -> { 变量key：变量value]

use std::collections::HashMap;
use std::fs;
use std::io::Error;
use serde::{Deserialize, Serialize};
use regex::Regex;

#[derive(Deserialize, Serialize, Clone)]
pub struct Env {
    id: u16,
    name: String,
    vars: HashMap<String, String>,
}
#[derive(Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct EnvPool {
    envs: Vec<Env>,
    max_id: u16,
    file_path: String,
    current_env: Option<u16>,
}

impl Env {
    pub fn get(&self, key: &str) -> Option<String> {
        self.vars.get(key).cloned()
    }

    pub fn set(&mut self, key: String, val: String) -> Option<String> {
        self.vars.insert(key, val)
    }


}

impl EnvPool {
    pub fn new(file_path: &str) -> EnvPool {
        EnvPool {
            envs: vec![],
            max_id: 0,
            file_path: file_path.to_string(),
            current_env: None,
        }
    }

    pub fn set_current_env(&mut self, id: u16) {
        self.current_env = Some(id);
    }

    pub fn get_current_env(&self) -> Option<&Env> {
        match self.current_env {
            None => None,
            Some(id) => self.get_env(id),
        }
    }
    pub fn get_with_express(&self, value: &str, env_id: u16) -> String {
        let reg = Regex::new(r"\$\{([^}]+)\}").unwrap();
        let parsed_value = reg.replace_all(value, |caps: &regex::Captures | {
            let var_name = &caps[1];
            self.get_env(env_id)
                .and_then(|env| env.get(var_name))
                .unwrap_or(format!("{}", value))
        });
        parsed_value.to_string()
    }

    pub fn get_with_express_for_current_env(&self, value: &str) -> String {
        match self.current_env {
            None => {value.to_string()}
            Some(id) => {
                self.get_with_express(value, id)
            }
        }
    }
    pub fn get_env(&self, id: u16) -> Option<&Env> {
        self.envs.iter().find(|env| env.id == id)
    }

    pub fn get_env_mut(&mut self, id: u16) -> Option<&mut Env> {
        self.envs.iter_mut().find(|env| env.id == id)
    }

    pub fn add_env(&mut self, name: String) -> u16 {
        if let Some(exist) = self.envs.iter().find(|env| env.name == name) {
            return exist.id;
        }

        self.max_id += 1;
        let env = Env {
            name,
            id: self.max_id,
            vars: HashMap::new(),
        };

        self.envs.push(env);

        self.max_id
    }


    pub fn remove_env(&mut self, id: u16) {
        self.envs.retain(|e| e.id != id)
        // write
    }

    pub fn load_all(&mut self) -> Result<(), Error> {
        let file_exist = fs::exists(&self.file_path)?;
        if !file_exist {
            fs::write(&self.file_path, "{}")?;
        }
        let env_json = fs::read_to_string(&self.file_path)?;
        let env_pool = serde_json::from_str::<EnvPool>(&env_json)?;
        self.envs = env_pool.envs;
        self.max_id = self.envs.iter()
            .max_by(|a,b| a.id.cmp(&b.id))
            .map(|env|env.id)
            .unwrap_or(0);
        self.current_env = env_pool.current_env;
        Ok(())
    }

    pub fn save(&mut self) -> Result<(), Error> {
        let env_json = serde_json::to_string_pretty(&self)?;
        fs::write(&self.file_path, env_json)?;
        Ok(())
    }
}

impl Default for EnvPool {
    fn default() -> Self {
        EnvPool {
            envs: vec![],
            max_id: 0,
            file_path: "".to_string(),
            current_env: None,
        }
    }
}
#[cfg(test)]
mod tests {
    use crate::env::env::EnvPool;
    use crate::env::env::Env;

    #[test]
    fn test_basic() {
        let mut env_pool = EnvPool::new("env_test.json");
        env_pool.load_all().unwrap();
        // assert_eq!(env_pool.envs.len(), 0);
        // assert_eq!(env_pool.max_id, 0);
        println!("{}, max_id: {}", env_pool.envs.len(), env_pool.max_id);
        // 获取环境并添加
        {
            // 临时借用 env_pool 进行检查
            let env_id = env_pool.add_env("test".to_string());
            let mut env: &mut Env = env_pool.get_env_mut(env_id).unwrap();

            // 修改 env，修改将影响到 env_pool 中的 env
            env.set("host".to_string(), "host000".to_string());
            env.set("port".to_string(), "port000".to_string());

            assert_eq!(env.get("host").unwrap(), "host000");
            assert_eq!(env.get("port").unwrap(), "port000");

        }
        {
            let env_id = env_pool.add_env("prod".to_string());
            let mut prod = env_pool.get_env_mut(env_id).unwrap();

            // 修改 env，修改将影响到 env_pool 中的 env
            prod.set("host".to_string(), "host111".to_string());
            prod.set("port".to_string(), "port111".to_string());

            assert_eq!(prod.get("host").unwrap(), "host111");
            assert_eq!(prod.get("port").unwrap(), "port111");
        }
        let envs = &env_pool.envs;
        assert_eq!(envs.len(), 2);

        env_pool.set_current_env(2);
        // 保存 env_pool 的修改
        env_pool.save().unwrap();
        // 测试解析表达式
        let parsed_value = env_pool.get_with_express("${host}:${port}", 1);
        assert_eq!(parsed_value, "host000:port000");

        let parsed_value = env_pool.get_with_express("${host}:${port}", 2);
        assert_eq!(parsed_value, "host111:port111");

        let parsed_value = env_pool.get_with_express("${host${port}}", 2);
        println!("{}", parsed_value);
    }
}