// src/audio.rs - Audio capture and FFT processing

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use parking_lot::Mutex;
use rustfft::{FftPlanner, num_complex::Complex};
use std::sync::Arc;
use keepawake::Builder;

const FFT_SIZE: usize = 4096;

/// 静音阈值：RMS 低于此值时视为无声，频谱清零
const SILENCE_THRESHOLD: f32 = 0.00001;

pub struct AudioCapture {
    stream: Option<cpal::Stream>,
    pub spectrum: Arc<Mutex<Vec<f32>>>,
    keep_awake_handle: Option<Box<dyn std::any::Any + Send>>,
}

impl AudioCapture {
    pub fn new(spectrum: Arc<Mutex<Vec<f32>>>) -> Self {
        Self { stream: None, spectrum, keep_awake_handle: None }
    }

    pub fn start(&mut self, bins: usize, keep_awake: bool) -> Result<(), String> {
        if keep_awake {
            if let Ok(handle) = Builder::default()
                .display(true)
                .idle(true)
                .sleep(true)
                .create() 
            {
                self.keep_awake_handle = Some(Box::new(handle));
            }
        }

        let host = cpal::default_host();
        let device = match Self::find_loopback_device(&host) {
            Some(d) => d,
            None => host.default_input_device().ok_or_else(|| "未找到任何音频输入设备".to_string())?
        };

        let config = device.default_input_config()
            .map_err(|e| format!("音频配置错误: {}", e))?;

        let spectrum = Arc::clone(&self.spectrum);
        let channels = config.channels() as usize;

        let sample_rate = config.sample_rate().0;

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => Self::build_stream::<f32>(&device, &config.into(), spectrum, channels, bins, sample_rate),
            cpal::SampleFormat::I16 => Self::build_stream::<i16>(&device, &config.into(), spectrum, channels, bins, sample_rate),
            cpal::SampleFormat::U16 => Self::build_stream::<u16>(&device, &config.into(), spectrum, channels, bins, sample_rate),
            _ => Self::build_stream::<f32>(&device, &config.into(), spectrum, channels, bins, sample_rate),
        }.map_err(|e| format!("音频流错误: {}", e))?;

        stream.play().map_err(|e| format!("播放错误: {}", e))?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.stream = None;
        self.keep_awake_handle = None;
        if let Some(mut s) = self.spectrum.try_lock() {
            s.iter_mut().for_each(|v| *v = 0.0);
        }
    }

    pub fn update_keep_awake(&mut self, keep_awake: bool) {
        if keep_awake {
            if self.keep_awake_handle.is_none() {
                if let Ok(handle) = Builder::default()
                    .display(true)
                    .idle(true)
                    .sleep(true)
                    .create() 
                {
                    self.keep_awake_handle = Some(Box::new(handle));
                }
            }
        } else {
            self.keep_awake_handle = None;
        }
    }

    fn find_loopback_device(host: &cpal::Host) -> Option<cpal::Device> {
        let devices = host.input_devices().ok()?;
        for d in devices {
            if let Ok(name) = d.name() {
                let n = name.to_lowercase();
                if n.contains("loopback") || n.contains("blackhole") || n.contains("soundflower")
                    || n.contains("stereo mix") || n.contains("what u hear") || n.contains("wave out")
                    || n.contains("monitor") || n.contains("virtual")
                {
                    return Some(d);
                }
            }
        }
        None
    }

    fn build_stream<T>(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        spectrum: Arc<Mutex<Vec<f32>>>,
        channels: usize,
        bins: usize,
        sample_rate: u32,
    ) -> Result<cpal::Stream, cpal::BuildStreamError>
    where
        T: cpal::Sample + cpal::SizedSample + 'static,
        f32: cpal::FromSample<T>,
    {
        let mut buffer: Vec<f32> = Vec::with_capacity(FFT_SIZE);
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let window: Vec<f32> = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos()))
            .collect();

        device.build_input_stream(
            config,
            move |data: &[T], _| {
                let mono: Vec<f32> = data.chunks(channels.max(1))
                    .map(|frame| frame.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() / channels as f32)
                    .collect();

                buffer.extend_from_slice(&mono);

                while buffer.len() >= FFT_SIZE {
                    let rms = (buffer[..FFT_SIZE].iter().map(|s| s * s).sum::<f32>() / FFT_SIZE as f32).sqrt();

                    if rms < SILENCE_THRESHOLD {
                        let mut s = spectrum.lock();
                        s.iter_mut().for_each(|v| *v = (*v * 0.7).max(0.0));
                    } else {
                        let mut input: Vec<Complex<f32>> = buffer[..FFT_SIZE].iter()
                            .enumerate()
                            .map(|(i, &s)| Complex::new(s * window[i], 0.0))
                            .collect();
                        fft.process(&mut input);

                        let half = FFT_SIZE / 2;
                        let magnitudes: Vec<f32> = input[..half].iter()
                            .enumerate()
                            .map(|(i, c)| {
                                let val = c.norm() / (FFT_SIZE as f32);
                                // 应用一个非常轻微的 1.5dB/Octave 倾斜（Tilt）
                                // 既能让高频稍微抬升，又不至于压制低频的表现
                                let freq_comp = (i as f32 + 1.0).powf(0.25); 
                                // 整体增益稍作提升，并对低频（前 20 个 FFT bin，约 200Hz 以下）给予额外补偿
                                let bass_bonus = if i < 20 { 1.5 } else { 1.0 };
                                val * 35.0 * freq_comp * bass_bonus
                            })
                            .collect();

                        let bin_data = compute_log_bins(&magnitudes, bins, half, sample_rate);

                        let mut s = spectrum.lock();
                        if s.len() == bins {
                            s.copy_from_slice(&bin_data);
                        }
                    }

                    buffer.drain(..FFT_SIZE / 2);
                }
            },
            |err| eprintln!("音频错误: {}", err),
            None,
        )
    }
}

fn compute_log_bins(magnitudes: &[f32], bins: usize, half: usize, sample_rate: u32) -> Vec<f32> {
    if bins == 0 { return vec![]; }
    
    // 映射频率范围 (20Hz - 20kHz)
    let min_freq = 20.0_f32;
    let max_freq = 20000.0_f32;
    let nyquist = sample_rate as f32 / 2.0;
    
    let min_idx = (min_freq / nyquist * half as f32).max(1.0);
    let max_idx = (max_freq / nyquist * half as f32).min(half as f32);
    
    (0..bins).map(|i| {
        let t0 = i as f32 / bins as f32;
        let t1 = (i + 1) as f32 / bins as f32;
        
        let start_f = min_idx * (max_idx / min_idx).powf(t0);
        let end_f = min_idx * (max_idx / min_idx).powf(t1);
        
        let start = start_f as usize;
        let end = (end_f as usize).max(start + 1).min(half);
        
        if end - start <= 1 {
            // 当一个视觉分桶对应不到一个完整的 FFT bin 时（通常在低频），使用线性插值
            let idx = start_f.floor() as usize;
            let fract = start_f.fract();
            if idx + 1 < half {
                magnitudes[idx] * (1.0 - fract) + magnitudes[idx + 1] * fract
            } else {
                magnitudes[idx.min(half - 1)]
            }
        } else {
            let slice = &magnitudes[start..end];
            // 低频增强：低频段取 Max 保持冲击感，高频段取 Avg 保持平稳
            let max = slice.iter().cloned().fold(0.0_f32, f32::max);
            let avg = slice.iter().sum::<f32>() / slice.len() as f32;
            
            let weight = (0.9 - (t0 * 0.6)).clamp(0.0, 1.0); // 低频 0.9 Max, 高频 0.3 Max
            max * weight + avg * (1.0 - weight)
        }
    }).collect()
}

impl Drop for AudioCapture {
    fn drop(&mut self) { self.stop(); }
}
