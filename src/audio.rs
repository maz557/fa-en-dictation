//! Audio helpers: resampling, WAV loading and sample conversion.

pub(crate) const SAMPLE_RATE: u32 = 16_000;

pub(crate) struct Resampler {
    ratio: f64,
    phase: f64,
    buf: Vec<f32>,
}

impl Resampler {
    pub(crate) fn new(rate: u32) -> Self {
        Self { ratio: rate as f64 / SAMPLE_RATE as f64, phase: 0.0, buf: Vec::new() }
    }

    pub(crate) fn push(&mut self, mono: &[f32]) -> Vec<f32> {
        self.buf.extend_from_slice(mono);
        let mut out = Vec::new();
        while (self.phase.floor() as usize) + 1 < self.buf.len() {
            let i = self.phase.floor() as usize;
            let t = (self.phase - i as f64) as f32;
            out.push(self.buf[i] * (1.0 - t) + self.buf[i + 1] * t);
            self.phase += self.ratio;
        }
        let keep = (self.phase.floor() as usize).min(self.buf.len());
        if keep > 0 {
            self.buf.drain(..keep);
            self.phase -= keep as f64;
        }
        out
    }

    pub(crate) fn flush(&mut self) -> Vec<f32> {
        let tail = self.buf.clone();
        self.buf.clear();
        self.phase = 0.0;
        tail
    }
}

/// Read a PCM16/PCM32/Float32 WAV file, mix to mono and resample to 16 kHz.
pub(crate) fn read_wav(path: &str) -> Result<Vec<f32>, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    read_wav_bytes(&b)
}

pub(crate) fn read_wav_bytes(b: &[u8]) -> Result<Vec<f32>, String> {
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("فایل WAVE معتبر نیست".into());
    }
    let mut pos = 12usize;
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data: Option<(usize, usize)> = None;
    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let size = u32::from_le_bytes(b[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let p = pos + 8;
        if p + size > b.len() {
            break;
        }
        match id {
            b"fmt " if size >= 16 => fmt = Some((
                u16::from_le_bytes(b[p..p + 2].try_into().unwrap()),
                u16::from_le_bytes(b[p + 2..p + 4].try_into().unwrap()),
                u32::from_le_bytes(b[p + 4..p + 8].try_into().unwrap()),
                u16::from_le_bytes(b[p + 14..p + 16].try_into().unwrap()),
            )),
            b"data" => { data = Some((p, size)); break; }
            _ => {}
        }
        pos = p + size + (size % 2);
    }
    let (af, channels, rate, bits) = fmt.ok_or("بخش fmt یافت نشد")?;
    let (start, size) = data.ok_or("بخش data یافت نشد")?;
    let channels = channels.max(1) as usize;
    let sample_bytes = (bits as usize / 8).max(1);
    let frame_bytes = sample_bytes * channels;
    let frames = size / frame_bytes.max(1);
    let mut mono = Vec::with_capacity(frames);
    for f in 0..frames {
        let off = start + f * frame_bytes;
        let mut sum = 0.0f32;
        for c in 0..channels {
            let o = off + c * sample_bytes;
            if o + sample_bytes > b.len() {
                break;
            }
            let v: f32 = match (af, bits) {
                (1, 16) => i16::from_le_bytes(b[o..o + 2].try_into().unwrap()) as f32 / 32768.0,
                (1, 32) => i32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as f32 / 2147483648.0,
                (3, 32) => f32::from_le_bytes(b[o..o + 4].try_into().unwrap()),
                _ => return Err("فقط PCM16 / PCM32 / Float32 پشتیبانی می‌شود".into()),
            };
            sum += v;
        }
        mono.push(sum / channels as f32);
    }
    let mut rs = Resampler::new(rate);
    let mut out = rs.push(&mono);
    out.extend(rs.flush());
    Ok(out)
}

pub(crate) fn to_mono<T: cpal::Sample>(data: &[T], channels: usize) -> Vec<f32>
where
    f32: cpal::FromSample<T>,
{
    let frames = data.len() / channels.max(1);
    let mut out = Vec::with_capacity(frames);
    for f in 0..frames {
        let mut s = 0.0f32;
        for c in 0..channels.max(1) {
            s += <f32 as cpal::FromSample<T>>::from_sample_(data[f * channels + c]);
        }
        out.push(s / channels.max(1) as f32);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampler_48k_to_16k_about_third() {
        let mut rs = Resampler::new(48_000);
        let input: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.01).sin()).collect();
        let out = rs.push(&input);
        let n = out.len() + rs.flush().len();
        assert!((n as i32 - 1600).abs() <= 2, "n={n}");
    }

    #[test]
    fn resampler_16k_is_passthrough_length() {
        let mut rs = Resampler::new(16_000);
        let input: Vec<f32> = (0..1000).map(|i| i as f32).collect();
        let mut out = rs.push(&input);
        out.extend(rs.flush());
        assert_eq!(out.len(), input.len());
        assert_eq!(out[10], 10.0);
    }

    fn wav_pcm16_mono(rate: u32, samples: &[i16]) -> Vec<u8> {
        let data_len = samples.len() * 2;
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data_len as u32).to_le_bytes());
        b.extend_from_slice(b"WAVE");
        b.extend_from_slice(b"fmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&rate.to_le_bytes());
        b.extend_from_slice(&(rate * 2).to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&(data_len as u32).to_le_bytes());
        for s in samples {
            b.extend_from_slice(&s.to_le_bytes());
        }
        b
    }

    #[test]
    fn wav_reader_reads_pcm16() {
        let wav = wav_pcm16_mono(16_000, &[0, 16384, -16384, 0]);
        let pcm = read_wav_bytes(&wav).unwrap();
        assert_eq!(pcm.len(), 4);
        assert!((pcm[1] - 0.5).abs() < 1e-4);
    }

    #[test]
    fn wav_reader_rejects_garbage() {
        assert!(read_wav_bytes(b"not a wav file at all").is_err());
    }
}
