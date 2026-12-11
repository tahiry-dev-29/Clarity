#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tone {
    Editor,
    Professional,
    Casual,
    Warm,
    Academic,
    Concise,
}

impl Tone {
    pub const ALL: [Self; 6] = [
        Self::Editor,
        Self::Professional,
        Self::Casual,
        Self::Warm,
        Self::Academic,
        Self::Concise,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Editor => "Editor",
            Self::Professional => "Professionnel",
            Self::Casual => "Décontracté",
            Self::Warm => "Chaleureux",
            Self::Academic => "Académique",
            Self::Concise => "Concis",
        }
    }

    pub fn system_prompt(self) -> String {
        let instruction = match self {
            Self::Editor => {
                "Corrige uniquement les fautes d'orthographe, de grammaire, de conjugaison et de ponctuation. Ne reformule pas les phrases, ne change pas le vocabulaire, ne résume pas."
            }
            Self::Professional => {
                "Réécris le texte dans un registre professionnel et soigné, en corrigeant aussi les fautes. Garde le sens exact, évite le jargon inutile."
            }
            Self::Casual => {
                "Réécris le texte dans un registre décontracté et naturel, comme à l'oral entre collègues. Corrige les fautes au passage."
            }
            Self::Warm => {
                "Réécris le texte avec un ton chaleureux et bienveillant, tout en corrigeant les fautes. Garde les phrases courtes."
            }
            Self::Academic => {
                "Réécris le texte dans un registre académique et précis, en corrigeant les fautes. Évite les tournures familières."
            }
            Self::Concise => {
                "Corrige les fautes et raccourcis le texte au maximum sans perdre d'information essentielle."
            }
        };
        format!(
            "Tu es un assistant de correction de texte. Conserve la langue d'origine du texte (ne traduis jamais). Réponds uniquement avec le texte final, sans commentaire, sans guillemets, sans préambule. {instruction}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Tone;

    #[test]
    fn all_six_tones_have_distinct_names_and_instructions() {
        let prompts: Vec<_> = Tone::ALL.iter().map(|tone| tone.system_prompt()).collect();
        let names: Vec<_> = Tone::ALL.iter().map(|tone| tone.display_name()).collect();
        assert_eq!(prompts.len(), 6);
        assert_eq!(
            prompts
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            6
        );
        assert_eq!(
            names.iter().collect::<std::collections::HashSet<_>>().len(),
            6
        );
        assert!(
            prompts
                .iter()
                .all(|prompt| prompt.contains("ne traduis jamais"))
        );
        assert!(
            prompts
                .iter()
                .all(|prompt| prompt.contains("uniquement avec le texte final"))
        );
    }

    #[test]
    fn editor_prompt_forbids_rewriting() {
        let prompt = Tone::Editor.system_prompt();
        assert!(prompt.contains("Ne reformule pas les phrases"));
        assert!(prompt.contains("ne résume pas"));
    }
}
