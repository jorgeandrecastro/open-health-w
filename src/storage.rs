use sled::Db;
use std::path::Path;

pub struct LocalMedicalStorage {
    db: Db,
}

impl LocalMedicalStorage {
    /// Initialise ou ouvre la base de données embarquée dans le dossier spécifié
    pub fn init<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let db = sled::open(path)
            .map_err(|e| format!("Impossible d'ouvrir le stockage Kernel: {}", e))?;
        Ok(Self { db })
    }

    /// Sauvegarde une session ou des données cliniques de façon atomique
    pub fn save_session(&self, key: &str, data: &str) -> Result<(), String> {
        self.db
            .insert(key.as_bytes(), data.as_bytes())
            .map_err(|e| format!("Échec de l'écriture sur le disque: {}", e))?;
        
        // Force la synchronisation physique avec le stockage matériel
        self.db.flush()
            .map_err(|e| format!("Erreur de synchronisation matérielle: {}", e))?;
            
        Ok(())
    }
    #[allow(dead_code)]
    /// Récupère des données stockées à partir d'une clé
    pub fn get_session(&self, key: &str) -> Result<Option<String>, String> {
        let result = self.db
            .get(key.as_bytes())
            .map_err(|e| format!("Erreur de lecture du stockage: {}", e))?;

        match result {
            Some(ivec) => {
                let data = String::from_utf8(ivec.to_vec())
                    .map_err(|e| format!("Erreur de décodage UTF-8 des données: {}", e))?;
                Ok(Some(data))
            }
            None => Ok(None),
        }
    }
}