use std::io::{self, Write};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;
use tokio::time::sleep;

pub struct TerminalUi;

impl TerminalUi {
    /// Affiche la bannière d'accueil du Kernel
    pub fn afficher_banniere() {
        println!("\x1B[1;36m=========================================================");
        println!("   OPEN HEALTH WORLD KERNEL v0.1.0 - SOUVERAIN & LOCAL   ");
        println!("=========================================================\x1B[0m");
    }

    /// Affiche le menu principal et récupère le choix de l'utilisateur
    pub fn demander_mode() -> String {
        println!("\n\x1B[1;33mChoisissez le mode d'analyse médicale :\x1B[0m");
        println!(" [1] Mode Questions Flash (Anamnèse / Tri rapide)");
        println!(" [2] Mode Analyse de Document PDF (Compte-rendu local)");
        println!(" [3] Quitter le Kernel");
        print!("\nVotre choix (1, 2 ou 3) : ");
        io::stdout().flush().unwrap();

        let mut choix = String::new();
        io::stdin().read_line(&mut choix).unwrap();
        choix.trim().to_string()
    }

    /// Récupère une entrée texte de l'utilisateur avec un prompt stylisé
    pub fn demander_input(prompt: &str) -> String {
        print!("{}", prompt);
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim().to_string()
    }

    /// Lance un Spinner animé dans un thread asynchrone séparé.
    /// Retourne le canal (tx) pour arrêter le spinner à la fin de l'inférence.
    pub fn lancer_spinner() -> (oneshot::Sender<()>, Instant) {
        let (tx, mut rx) = oneshot::channel::<()>();
        let start_time = Instant::now();

        // Le Spinner tourne de manière asynchrone en arrière-plan
        tokio::spawn(async move {
            let symboles = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
            let mut i = 0;
            
            println!("\n\x1B[1;35m[INFO] Souveraineté totale Linux (0 octet cloud) - Inférence locale CPU...");
            loop {
                // On vérifie si le signal d'arrêt a été reçu
                if rx.try_recv().is_ok() {
                    break;
                }
                
                // Efface la ligne courante et réaffiche le spinner
                print!("\r\x1B[1;32m{} Le Kernel réfléchit...\x1B[0m", symboles[i]);
                io::stdout().flush().unwrap();
                
                i = (i + 1) % symboles.len();
                sleep(Duration::from_millis(80)).await;
            }
            // Nettoie la ligne du spinner une fois arrêté
            print!("\r                                                 \r");
            io::stdout().flush().unwrap();
        });

        (tx, start_time)
    }

    /// Affiche le résultat final de l'IA avec le temps exact de calcul
    pub fn afficher_resultat(synthesis: &str, duree: Duration) {
        println!("\n\x1B[1;34m=== ANALYSE CLINIQUE GÉNÉRÉE EN LOCAL (CPU) ===\x1B[0m");
        println!("{}", synthesis);
        println!("\x1B[1;34m================================================\x1B[0m");
        println!("\x1B[1;32m[SUCCÈS] Temps de réponse : {:.2?} | Données restées sur cette machine.\x1B[0m\n", duree);
    }
}