//! Continuous stereo synthesis. Each section has a resonant pitch, a sound
//! source and a cadence. The audio thread owns the filters and delay lines.
use bevy::{
    audio::{ChannelCount, Decodable, SampleRate, Source},
    prelude::{Asset, TypePath},
};
use sim::sites::{Area, Building, Location, Wing};
use std::{f64::consts::TAU, time::Duration};

const RATE: usize = 24000;

#[derive(Asset, TypePath, Clone, Copy, PartialEq, Eq)]
pub(super) enum Track {
    Room(Option<Location>),
    Chorus,
    Fist,
    LiftCall,
    Evening,
}

#[derive(Clone, Copy)]
enum Voice {
    Fist,
    LiftCall,
    Evening,
    Bell,
    Paper,
    Rail,
    Relay,
    Pump,
    Water,
    Birds,
    Press,
    Air,
    Chorus,
}

impl Track {
    /// Voice, fundamental in Hz and mean seconds between foreground sounds.
    fn score(self) -> (Voice, f64, f64) {
        use Area::*;
        use Voice::*;
        let site = match self {
            Track::Room(site) => site,
            Track::Evening => return (Evening, 196., 12.),
            Track::Chorus => return (Chorus, 73.42, 7.3),
            Track::Fist => return (Fist, 52., 2.),
            Track::LiftCall => return (LiftCall, 384., 0.245),
        };
        match site.map_or(Market, Location::area) {
            Assembly => (Bell, 220., 9.2),
            Concourse => (Rail, 110., 7.6),
            Archives => (Paper, 196., 4.7),
            Observatory => (Air, 164.81, 8.9),
            Control => (Relay, 146.83, 3.6),
            Substation => (Pump, 60., 4.9),
            Banking => (Paper, 246.94, 2.7),
            Offices => (Paper, 174.61, 3.4),
            Vault => (Relay, 82.41, 8.2),
            Reservoir => (Water, 98., 2.1),
            Treatment => (Pump, 73.42, 2.8),
            Aqueduct => (Water, 146.83, 1.35),
            Glasshouse => (Birds, 392., 5.1),
            Laboratory => (Air, 130.81, 4.4),
            Beds => (Birds, 329.63, 7.8),
            Security => (Relay, 123.47, 4.8),
            Detention => (Relay, 98., 6.6),
            Studio => (Paper, 220., 5.4),
            Transmission => (Air, 196., 3.9),
            Nave => (Bell, 130.81, 11.7),
            Access => (Bell, 329.63, 7.1),
            Halls => (Press, 73.42, 6.4),
            Tunnels => (Rail, 65.41, 10.7),
            Excavation => (Press, 55., 3.2),
            Plaza => (Birds, 440., 6.3),
            Market => (Rail, 146.83, 5.8),
            Residence => (Air, 110., 7.5),
            Factory => (Press, 82.41, 2.09),
            Hospital => (Air, 146.83, 5.4),
            Shop => (Bell, 293.66, 5.8),
        }
    }
}

impl Decodable for Track {
    type Decoder = Stream;
    fn decoder(&self) -> Stream {
        let (voice, hz, interval) = self.score();
        // Numbered buildings share their trade, but have different room
        // resonances. Service wings have shorter, closer reflections.
        let mut room = 0;
        let mut scale = 1.;
        if let Track::Room(Some(site)) = self {
            if let Building::Street(lot) = site.building() {
                room = lot.ring() * 128 + lot.plot();
                scale += (room * 37 % 17) as f64 * 0.015 - 0.12;
            }
            if site.wing() == Wing::Service {
                scale *= 0.72;
            }
        }
        Stream {
            voice,
            hz,
            interval,
            frame: 0,
            right: None,
            noise: 0x723ade79 ^ room as u32,
            low: 0.,
            mid: 0.,
            high: 0.,
            echo_l: vec![0.; (2791. * scale) as usize],
            echo_r: vec![0.; (3761. * scale) as usize],
            next: if matches!(voice, Voice::Fist) {
                0.
            } else {
                0.65
            },
            start: -20.,
            pitch: hz,
        }
    }
}

pub(super) struct Stream {
    voice: Voice,
    hz: f64,
    interval: f64,
    frame: usize,
    right: Option<f32>,
    noise: u32,
    low: f32,
    mid: f32,
    high: f32,
    echo_l: Vec<f32>,
    echo_r: Vec<f32>,
    next: f64,
    start: f64,
    pitch: f64,
}

fn wave(cycles: f64) -> f32 {
    (cycles * TAU).sin() as f32
}

impl Stream {
    fn stereo(&mut self) -> (f32, f32) {
        use Voice::*;
        let t = self.frame as f64 / RATE as f64;
        self.noise = self.noise.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = self.noise as i32 as f32 / i32::MAX as f32;
        if t >= self.next {
            self.start = t;
            let variation = if matches!(self.voice, Press | Pump) {
                0.015
            } else {
                0.32
            };
            self.next = t + self.interval * (1. + variation * f64::from(noise));
            let ratio = [1., 1.5, 1.125, 1.25][((self.noise >> 21) & 3) as usize];
            self.pitch = self.hz * ratio;
        }
        // Three bands of air, from the structure to the vents overhead.
        self.low += 0.018 * (noise - self.low);
        self.mid += 0.14 * (noise - self.mid);
        self.high += 0.58 * (noise - self.high);
        let rumble = self.low * 8.;
        let wind = (self.mid - self.low) * 3.;
        let hiss = (self.high - self.mid) * 2.;
        let breath = 0.76 + 0.17 * wave(0.081 * t) + 0.07 * wave(0.193 * t);
        let age = t - self.start;
        let phase = self.pitch * age;
        let base = self.hz * t;
        let attack = (age * 130.).min(1.) as f32;
        let decay = |rate: f64| attack * (-age * rate).exp() as f32;
        let progress = age / (self.next - self.start);
        let sweep = (0.5 - 0.5 * wave(0.25 + progress)).powi(3);
        let bed = (0.011 * rumble + 0.004 * wind) * breath;
        let sound = match self.voice {
            Fist => {
                // A short crack over a low resonance that drops in pitch.
                let body = wave(base + 1.9 * (1. - (-46. * t).exp()));
                let (left, right) = self.echo(
                    0.19 * body * decay(14.) + 0.10 * wind * decay(52.) + 0.06 * hiss * decay(125.),
                );
                let tail = (-4. * t).exp() as f32;
                return (left * tail, right * tail);
            }
            LiftCall => {
                // A short metal click and the lower resonance of the button housing.
                let tap = |age: f64| {
                    if age < 0. {
                        return 0.;
                    }
                    let phase = age * self.hz;
                    (0.09 * wave(phase) + 0.055 * wave(phase * 2.73)) * (-age * 39.).exp() as f32
                        + 0.095 * hiss * (-age * 190.).exp() as f32
                };
                return self.echo(tap(t - 0.10) + 0.84 * tap(t - 0.10 - self.interval));
            }
            Evening => {
                // Two transit chimes, then a distant filtered PA cadence.
                let chime = |delay: f64, ratio: f64| {
                    let a = (age - delay).max(0.);
                    let p = self.hz * ratio * a;
                    (wave(p) + 0.32 * wave(p * 2.01)) * 0.036 * (-1.6 * a).exp() as f32
                };
                let syllables =
                    (0.5 + 0.5 * wave(3.7 * age + 0.14 * f64::from(wave(1.4 * age)))).powi(2);
                let voice = wave(0.71 * phase + 0.65 * f64::from(wave(1.87 * age)));
                let pa = if (1.7..5.2).contains(&age) {
                    0.01 * syllables * (wind + voice + 0.35 * wave(phase * 4.2))
                } else {
                    0.
                };
                chime(0., 2.)
                    + chime(0.62, 1.5)
                    + pa
                    + 0.008 * wave(base * 0.5)
                    + 0.005 * wave(base * 0.75)
            }
            Bell => {
                decay(0.93)
                    * (0.043 * wave(phase)
                        + 0.017 * wave(2.012 * phase)
                        + 0.011 * wave(2.71 * phase) * decay(1.3))
            }
            Paper => {
                (0.022 * wind + 0.012 * hiss) * decay(6.)
                    + 0.021 * (wave(phase) + hiss) * decay(55.)
            }
            Rail => {
                sweep
                    * (0.026 * rumble
                        + 0.009 * wind
                        + 0.014 * wave(phase * (1.055 - 0.052 * progress)))
            }
            Relay => {
                0.01 * wave(base) * breath
                    + decay(23.) * (0.05 * wave(2. * phase) + 0.024 * hiss + 0.035 * wave(phase))
            }
            Pump => {
                (0.018 * wave(base) + 0.009 * wave(base * 2.004) + 0.012 * wind)
                    * (0.55 + 0.45 * sweep)
                    + 0.009 * rumble
            }
            Water => {
                (0.018 * wind + 0.01 * hiss) * breath
                    + 0.037 * decay(15.) * wave(phase * (3. + age * 4.))
            }
            Birds => {
                let chirp = |a: f64| {
                    if !(0. ..0.17).contains(&a) {
                        return 0.;
                    }
                    wave(a / 0.34).powi(2) * wave(self.pitch * a * (3.8 + 3. * a))
                };
                0.017 * (chirp(age) + 0.66 * chirp((age - 0.22) * 1.12)) + 0.006 * wind * breath
            }
            Press => {
                decay(8.) * (0.065 * wave(phase) + 0.027 * wave(2.37 * phase) + 0.036 * rumble)
                    + 0.014 * sweep * wind
                    + 0.007 * wave(base)
            }
            Air => {
                sweep * (0.013 * wind + 0.012 * wave(base * 1.498)) + 0.008 * wave(base) * breath
            }
            // A close pair beating against a sustained fifth, heard in
            // every building as its own mechanical rhythm recedes.
            Chorus => {
                return self.echo(
                    0.027 * (wave(base) + wave(base + 0.46 * t))
                        + 0.021 * wave(base * 1.501)
                        + 0.011 * wave(base * 3.014) * breath,
                );
            }
        };
        self.echo(bed + sound)
    }

    fn echo(&mut self, dry: f32) -> (f32, f32) {
        // Unequal cross-fed reflections keep a centred source wide in headphones.
        let l = self.frame % self.echo_l.len();
        let r = self.frame % self.echo_r.len();
        let left = self.echo_l[l];
        let right = self.echo_r[r];
        self.echo_l[l] = dry + 0.41 * right;
        self.echo_r[r] = dry + 0.37 * left;
        (2. * (dry + 0.35 * left), 2. * (dry + 0.35 * right))
    }
}

impl Iterator for Stream {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.right.take() {
            return Some(right);
        }
        if matches!(self.voice, Voice::LiftCall | Voice::Fist) && self.frame >= RATE {
            return None;
        }
        let (left, right) = self.stereo();
        self.frame += 1;
        self.right = Some(right);
        Some(left)
    }
}

impl Source for Stream {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE as u32).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        matches!(self.voice, Voice::LiftCall | Voice::Fist).then_some(Duration::from_secs(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fist_impact_is_a_single_bounded_thud() {
        let samples: Vec<_> = Track::Fist.decoder().take(2 * RATE + 1).collect();
        assert_eq!(samples.len(), 2 * RATE);
        let peak = |s: &[f32]| s.iter().map(|v| v.abs()).fold(0_f32, f32::max);
        assert!((0.2..1.).contains(&peak(&samples[..RATE / 10])));
        assert!(peak(&samples) < 1.);
        assert!(peak(&samples[RATE..]) < 0.01);
    }

    #[test]
    fn lift_recording_has_two_distinct_taps_then_stops() {
        let samples: Vec<_> = Track::LiftCall.decoder().take(2 * RATE + 1).collect();
        assert_eq!(samples.len(), 2 * RATE);
        let peaks: Vec<_> = samples
            .chunks(RATE / 10)
            .map(|chunk| chunk.iter().map(|x| x.abs()).fold(0., f32::max))
            .collect();
        assert!(peaks.iter().all(|&peak| peak < 1.));
        assert_eq!(
            // Count onsets. The second tap starts 5 ms before a bin boundary.
            peaks
                .windows(2)
                .enumerate()
                .filter_map(|(i, pair)| (pair[0] <= 0.17 && pair[1] > 0.17).then_some(i + 1))
                .collect::<Vec<_>>(),
            [2, 6]
        );
    }

    #[test]
    fn every_room_and_the_chorus_produce_distinct_bounded_stereo() {
        let mut signatures = std::collections::BTreeSet::new();
        let tracks = crate::playtest::areas()
            .map(|p| Track::Room(Some(p.location)))
            .chain([Track::Chorus, Track::Evening]);
        for track in tracks {
            let mut stream = track.decoder();
            assert_eq!(stream.channels().get(), 2);
            let mut stereo = false;
            let mut peak = 0_f32;
            let mut signature = Vec::new();
            for frame in 0..RATE * 8 {
                let left = stream.next().unwrap();
                let right = stream.next().unwrap();
                assert!(left.is_finite() && right.is_finite());
                peak = peak.max(left.abs()).max(right.abs());
                stereo |= (left - right).abs() > 0.001;
                if frame % 960 == 0 {
                    signature.push((left * 32767.) as i16);
                }
            }
            assert!(stereo && (0.01..0.5).contains(&peak), "peak {peak}");
            assert!(signatures.insert(signature), "duplicate soundscape");
        }
    }
}
