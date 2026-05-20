use std::path::Path;

/// Extrait l'intégralité du texte d'un fichier PDF local
pub fn extract_text_from_pdf<P: AsRef<Path>>(path: P) -> Result<String, String> {
    let path_ref = path.as_ref();
    if !path_ref.exists() {
        return Err(format!("Le fichier n'existe pas : {:?}", path_ref.display()));
    }

    pdf_extract::extract_text(path_ref)
        .map_err(|e| format!("Échec du parsing du document PDF : {}", e))
}