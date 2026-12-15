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
    pub live_diff: f32,
    pub is_active: bool,
    pub last_avg: Option<(String, f32)>,
}

impl Default for TunerReading {
    fn default() -> Self {
        Self {
            note_name: "-".to_string(),
            live_diff: 0.00,
            is_active: false,
            last_avg: None,
        }
    }
}

pub struct TunerTracker {
    current_note: Option<String>,
    samples: Vec<f32>,
    smoothed_diff: f32,
    last_avg: Option<(String, f32)>,
}

impl TunerTracker {
    pub fn new() -> Self {
        Self {
            current_note: None,
            samples: Vec::new(),
            smoothed_diff: 0.0,
            last_avg: None,
        }
    }

    pub fn update(&mut self, freq: Option<f32>) -> TunerReading {
        match freq.and_then(find_note_and_cents) {
            Some((note, cents)) => {
                if self.current_note.as_deref() != Some(note) {
                    self.current_note = Some(note.to_string());
                    self.samples.clear();
                    self.smoothed_diff = cents;
                } else {
                    self.smoothed_diff = 0.75 * self.smoothed_diff + 0.25 * cents;
                }

                self.samples.push(cents);

                TunerReading {
                    note_name: note.to_string(),
                    live_diff: self.smoothed_diff,
                    is_active: true,
                    last_avg: self.last_avg.clone(), // Uvek šalji poslednji sačuvani prosek
                }
            }
            None => {
                if let Some(note) = self.current_note.take() {
                    if self.samples.len() >= 3 {
                        let valid_samples = &self.samples[2..];
                        let sum: f32 = valid_samples.iter().sum();
                        let avg = sum / valid_samples.len() as f32;
                        self.last_avg = Some((note, avg));
                    }
                    self.samples.clear();
                }

                TunerReading {
                    note_name: "-".to_string(),
                    live_diff: 0.0,
                    is_active: false,
                    last_avg: self.last_avg.clone(), // Prosledi prosek i u tišini
                }
            }
        }
    }
}

fn find_note_and_cents(freq: f32) -> Option<(&'static str, f32)> {
    let string = GUITAR_STRINGS
        .iter()
        .find(|s| freq >= s.min_freq && freq <= s.max_freq)?;
    let cents = 1200.0 * (freq / string.target_freq).log2();
    Some((string.name, cents))
}
//
// pub fn analyze_frequency(freq: f32) -> Option<TunerReading> {
//     // Pronađi žicu u čiji opseg upada detektovana frekvencija
//     let string = GUITAR_STRINGS
//         .iter()
//         .find(|s| freq >= s.min_freq && freq <= s.max_freq)?;
//
//     // Formula za razliku u centima: 1200 * log2(f / f_target)
//     // Ako želiš čistu razliku u Hz umesto centi, koristi: (freq - string.target_freq).round() as i32
//     let cents = 1200.0 * (freq / string.target_freq).log2();
//
//     Some(TunerReading {
//         note_name: string.name.to_string(),
//         live_diff: cents.round() as f32,
//         is_active: true,
//         last_avg: None,
//     })
// }
