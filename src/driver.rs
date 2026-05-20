use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;

#[async_trait]
pub trait MedicalModelDriver {
    async fn compute_inference(&self, system_prompt: &str, raw_context: &str) -> Result<String, String>;
}

pub struct DeepSeekCpuDriver {
    client: Client,
    api_url: String,
    model_name: String,
}

impl DeepSeekCpuDriver {
    /// Instancie le pilote connecté au service Ollama local
    pub fn new(port: u16, model_name: &str) -> Self {
        Self {
            client: Client::new(),
            api_url: format!("http://localhost:{}/api/generate", port),
            model_name: model_name.to_string(),
        }
    }
}

#[async_trait]
impl MedicalModelDriver for DeepSeekCpuDriver {
    async fn compute_inference(&self, system_prompt: &str, raw_context: &str) -> Result<String, String> {
        let full_prompt = format!("{}\n\n[DONNÉES CIBLE]:\n{}", system_prompt, raw_context);

        let payload = json!({
            "model": self.model_name,
            "prompt": full_prompt,
            "stream": false
        });

        let response = self.client
            .post(&self.api_url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("Échec de communication avec l'IA locale: {}", e))?;

        if response.status().is_success() {
            let res_body: serde_json::Value = response.json().await
                .map_err(|e| format!("Erreur lors du décodage du flux JSON: {}", e))?;
            
            let output = res_body["response"]
                .as_str()
                .unwrap_or("")
                .to_string();
                
            Ok(output)
        } else {
            Err(format!("Le moteur d'inférence a retourné une erreur: {}", response.status()))
        }
    }
}