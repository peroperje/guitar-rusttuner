use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use pitch_detection::detector::PitchDetector;
use pitch_detection::detector::mcleod::McLeodDetector;
use std::sync::mpsc::Sender;

use crate::tuner::{TunerReading, analyze_frequency};

pub fn start_audio_thread(tx: Sender<TunerReading>) {
    std::thread::spawn(move || {
        let host = cpal::default_host();
        let device = host.default_input_device().expect("Nije pronađen mikrofon");
        let config = device
            .default_input_config()
            .expect("Greška pri konfiguraciji ulaza");
        let sample_rate = config.sample_rate().0 as usize;

        // Prozor od 4096 odbiraka daje odličnu preciznost za nisku E2 žicu
        const WINDOW_SIZE: usize = 4096;
        const PADDING: usize = WINDOW_SIZE / 2;
        let mut detector = McLeodDetector::new(WINDOW_SIZE, PADDING);
        let mut sample_buffer: Vec<f32> = Vec::with_capacity(WINDOW_SIZE);

        let stream = device
            .build_input_stream(
                &config.into(),
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    for &sample in data {
                        sample_buffer.push(sample);

                        if sample_buffer.len() >= WINDOW_SIZE {
                            // 1. Provera glasnoće (Noise Gate) da ignorišemo tišinu
                            let rms = (sample_buffer.iter().map(|s| s * s).sum::<f32>()
                                / WINDOW_SIZE as f32)
                                .sqrt();

                            if rms > 0.01 {
                                // 2. Detekcija frekvencije
                                if let Some(pitch) = detector.get_pitch(
                                    &sample_buffer,
                                    sample_rate,
                                    5.0,  // Power threshold
                                    0.75, // Clarity threshold (0.0 - 1.0)
                                ) {
                                    if let Some(reading) = analyze_frequency(pitch.frequency) {
                                        let _ = tx.send(reading);
                                    }
                                }
                            } else {
                                let _ = tx.send(TunerReading::default());
                            }

                            // Pomeri bafer za polovinu prozora radi bržeg odziva
                            sample_buffer.drain(0..WINDOW_SIZE / 2);
                        }
                    }
                },
                |err| eprintln!("Audio stream greška: {}", err),
                None,
            )
            .expect("Neuspešno kreiranje audio strima");

        stream.play().expect("Neuspešno pokretanje audio strima");

        // Održavaj nit živom
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
}
