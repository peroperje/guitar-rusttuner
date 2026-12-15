use crate::tuner::TunerReading;
use std::sync::mpsc::Sender;

#[cfg(any(not(target_os = "linux"), feature = "alsa"))]
pub fn start_audio_thread(tx: Sender<TunerReading>) {
    use crate::tuner::TunerTracker;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use pitch_detection::detector::PitchDetector;
    use pitch_detection::detector::mcleod::McLeodDetector;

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

#[cfg(all(target_os = "linux", not(feature = "alsa")))]
pub fn start_audio_thread(tx: Sender<TunerReading>) {
    use crate::tuner::TunerTracker;
    use pitch_detection::detector::PitchDetector;
    use pitch_detection::detector::mcleod::McLeodDetector;
    use std::io::Read;
    use std::process::{Command, Stdio};
    std::thread::spawn(move || {
        let sample_rate: usize = 44100;
        const WINDOW_SIZE: usize = 4096;
        const PADDING: usize = WINDOW_SIZE / 2;

        let mut tracker = TunerTracker::new();

        // Pokrećemo sistemski `parec` koji strimuje sirovi audio na stdout
        let mut child = Command::new("parec")
            .args([
                "--format=float32le", // 32-bitni float (little-endian), isti kao u cpal-u
                "--channels=1",       // Mono zvuk (dovoljan za gitaru)
                "--rate=44100",       // Sample rate
                "--latency-msec=20",  // Niska latencija da štimer ne kasni
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("Error: the command `parec` doesn't exist");

        let mut stdout = child.stdout.take().expect("Can't open stdout");

        let mut detector = McLeodDetector::new(WINDOW_SIZE, PADDING);
        let mut sample_buffer: Vec<f32> = Vec::with_capacity(WINDOW_SIZE);

        // Bafer za čitanje sirovih bajtova (1024 odbirka * 4 bajta po f32)
        let mut raw_bytes = [0u8; 4096];

        while let Ok(bytes_read) = stdout.read(&mut raw_bytes) {
            if bytes_read == 0 {
                break; // Strim je prekinut
            }

            // Svaka 4 bajta pretvaramo u jedan f32 odbirak
            for chunk in raw_bytes[..bytes_read].chunks_exact(4) {
                let sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                sample_buffer.push(sample);

                if sample_buffer.len() >= WINDOW_SIZE {
                    //1. Noise gate
                    let rms = (sample_buffer.iter().map(|s| s * s).sum::<f32>()
                        / WINDOW_SIZE as f32)
                        .sqrt();
                    //***New Code start
                    let detected_freq = if rms > 0.01 {
                        detector
                            .get_pitch(&sample_buffer, sample_rate, 5.0, 0.75)
                            .map(|p| p.frequency)
                    } else {
                        None
                    };

                    let reading = tracker.update(detected_freq);
                    let _ = tx.send(reading);

                    sample_buffer.drain(0..WINDOW_SIZE / 2);
                }
            }
        }

        // Gasimo `parec` proces ako nit izađe iz petlje
        let _ = child.kill();
    });
}
