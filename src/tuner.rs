#[derive(Debug, Clone, Copy)]
pub struct GuitarNote {
    pub name: &'static str,
    pub target_freq: f32,
    pub min_freq: f32,
    pub max_freq: f32,
}

// Standardni E štim sa definisanim opsezima oko svake žice
pub const GUITAR_STRINGS: [GuitarNote; 6] = [
    GuitarNote {
        name: "E2",
        target_freq: 82.41,
        min_freq: 65.0,
        max_freq: 95.0,
    },
    GuitarNote {
        name: "A2",
        target_freq: 110.00,
        min_freq: 95.0,
        max_freq: 128.0,
    },
    GuitarNote {
        name: "D3",
        target_freq: 146.83,
        min_freq: 128.0,
        max_freq: 170.0,
    },
    GuitarNote {
        name: "G3",
        target_freq: 196.00,
        min_freq: 170.0,
        max_freq: 220.0,
    },
    GuitarNote {
        name: "B3",
        target_freq: 246.94,
        min_freq: 220.0,
        max_freq: 285.0,
    },
    GuitarNote {
        name: "E4",
        target_freq: 329.63,
        min_freq: 285.0,
        max_freq: 400.0,
    },
];

#[derive(Debug, Clone)]
pub struct TunerReading {
    pub note_name: String,
    pub diff: i32, // Razlika od ciljanog tona (u centima, 0 = naštimovano)
    pub frequency: f32,
    pub is_active: bool,
}

impl Default for TunerReading {
    fn default() -> Self {
        Self {
            note_name: "-".to_string(),
            diff: 0,
            frequency: 0.0,
            is_active: false,
        }
    }
}

pub fn analyze_frequency(freq: f32) -> Option<TunerReading> {
    // Pronađi žicu u čiji opseg upada detektovana frekvencija
    let string = GUITAR_STRINGS
        .iter()
        .find(|s| freq >= s.min_freq && freq <= s.max_freq)?;

    // Formula za razliku u centima: 1200 * log2(f / f_target)
    // Ako želiš čistu razliku u Hz umesto centi, koristi: (freq - string.target_freq).round() as i32
    let cents = 1200.0 * (freq / string.target_freq).log2();

    Some(TunerReading {
        note_name: string.name.to_string(),
        diff: cents.round() as i32,
        frequency: freq,
        is_active: true,
    })
}
