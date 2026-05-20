mod storage;
mod parser;
mod driver;
mod ui;

use storage::LocalMedicalStorage;
use driver::{DeepSeekCpuDriver, MedicalModelDriver};
use ui::TerminalUi;

#[tokio::main]
async fn main() {
    TerminalUi::afficher_banniere();

    // 1. Initialisation du stockage embarqué
    let storage_path = "./open_health_w_db";
    println!("[INFO] Initialisation de la base locale Sled sur '{}'...", storage_path);
    let storage = match LocalMedicalStorage::init(storage_path) {
        Ok(store) => store,
        Err(e) => {
            eprintln!("\x1B[1;31m[ERREUR CRITIQUE] : {}\x1B[0m", e);
            return;
        }
    };

    // Configuration du moteur d'inférence CPU
    // 2. Récupération du modèle via les arguments de la ligne de commande
   let args: Vec<String> = std::env::args().collect();
   let model_target = if args.len() > 1 {
     &args[1]
     } else {
    "deepseek-r1:1.5b" // Modèle par défaut si aucun argument n'est fourni
    };

   // Configuration du moteur d'inférence CPU avec le modèle dynamique
   let engine = DeepSeekCpuDriver::new(11434, model_target);
    println!("[KERNEL] Moteur d'inférence configuré sur le modèle : \x1B[1;32m{}\x1B[0m", model_target);
    
    // CONSIGNE SYSTÈME MODIFIÉE : Force l'adaptation à la langue de l'utilisateur
    let system_instruction = "You are the Open Health Kernel. Analyze the following medical request or document, extract the main pathologies or symptoms, and provide a strict clinical synthesis. CRITICAL: You MUST detect the language used in the user's input and reply exclusively in that SAME language (e.g., if the user writes in French, reply in French; if in English, reply in English).";

    // 2. Boucle interactive continue
    loop {
        let choix = TerminalUi::demander_mode();

        let texte_a_analyser: String;
        let _log_key: String;

        match choix.as_str() {
            "1" => {
                // --- MODE 1 : QUESTIONS FLASH ---
                println!("\n\x1B[1;36m--- MODE QUESTIONS FLASH ACTIVÉ ---\x1B[0m");
                let question = TerminalUi::demander_input("Posez votre question médicale : ");
                if question.is_empty() { continue; }
                
                texte_a_analyser = question;
                _log_key = format!("QUESTION_{}", tokio::time::Instant::now().elapsed().as_secs());
                
                if let Err(e) = storage.save_session(&_log_key, &texte_a_analyser) {
                    eprintln!("[ALERTE DISQUE] Sauvegarde impossible : {}", e);
                }
            }
            "2" => {
    // --- MODE 2 : ANALYSE PDF ---
    println!("\n\x1B[1;36m--- MODE ANALYSE PDF ACTIVÉ ---\x1B[0m");
    let pdf_target = TerminalUi::demander_input("Nom du fichier PDF (ex: votre_document_test.pdf) : ");
    if pdf_target.is_empty() { continue; }

    println!("[INFO] Extraction des données du document '{}'...", pdf_target);
    
    // MODIFICATION ICI : On forge le chemin correct vers le dossier Documents
    let full_path = format!("Documents/{}", pdf_target);

    match parser::extract_text_from_pdf(&full_path) { // On passe full_path au lieu de pdf_target
        Ok(text) => {
            texte_a_analyser = text;
            _log_key = format!("PDF_{}", pdf_target.replace('.', "_"));
            if let Err(e) = storage.save_session(&_log_key, &texte_a_analyser) {
                eprintln!("[ALERTE DISQUE] : {}", e);
            }
        }
        Err(_) => {
            // Affichage d'erreur ultra-pro et dynamique sans tricher
            eprintln!("\x1B[1;31m[ERREUR] : Le fichier n'existe pas dans le dossier Documents\x1B[0m");
            eprintln!("[AIDE] Assure-toi de placer le fichier dans : /home/jorge-andre/projets/open-health-w/Documents/\n");
            continue;
        }
    }
}
            "3" => {
                println!("\n\x1B[1;32m[Kernel] Fermeture sécurisée d'Open Health World. Au revoir .\x1B[0m");
                break;
            }
            _ => {
                println!("\x1B[1;31m[ERREUR] Choix invalide. Tapez 1, 2 ou 3.\x1B[0m");
                continue;
            }
        }

        // 3. Traitement de l'Inférence avec Spinner et Chronomètre
        if !texte_a_analyser.is_empty() {
            let (stop_spinner, start_time) = TerminalUi::lancer_spinner();
            
            let inference_result = engine.compute_inference(system_instruction, &texte_a_analyser).await;
            
            let _ = stop_spinner.send(());
            let duree = start_time.elapsed();

            match inference_result {
                Ok(synthesis) => {
                    TerminalUi::afficher_resultat(&synthesis, duree);
                }
                Err(e) => {
                    eprintln!("\n\x1B[1;31m[ÉCHEC INFERENCE] : {}\x1B[0m", e);
                    eprintln!("[AIDE] Vérifie qu'Ollama tourne avec 'ollama run {}'\n", model_target);
                }
            }
        }
    }
}