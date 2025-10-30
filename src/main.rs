use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn main() -> Result<()> {
    println!("开始 WASAPI Loopback 录制演示...");

    // 初始化默认 host
    let host = cpal::default_host();

    // 获取默认输入设备（用于 loopback）
    let device = host
        .default_input_device()
        .context("没有找到默认输入设备")?;

    println!("使用设备: {}", device.name()?);

    // 获取支持的输入配置
    let config = device
        .default_input_config()
        .context("无法获取默认输入配置")?;

    println!("配置: {:?}", config);

    // 提取配置信息以供后续使用
    let sample_rate = config.sample_rate().0;
    let channels = config.channels() as u16;

    // 用于存储录制数据的向量
    let recorded_data = Arc::new(Mutex::new(Vec::new()));
    let recorded_data_clone = Arc::clone(&recorded_data);

    // 录制开始时间
    let start_time = Instant::now();

    // 构建输入流
    let stream = device.build_input_stream(
        &config.into(),
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            // 检查是否已经录制了 5 秒
            if start_time.elapsed() >= Duration::from_secs(5) {
                return;
            }

            // 将数据添加到录制向量中
            let mut recorded = recorded_data_clone.lock().unwrap();
            recorded.extend_from_slice(data);
        },
        move |err| {
            eprintln!("音频流错误: {}", err);
        },
        None,
    )?;

    // 开始录制
    stream.play()?;
    println!("开始录制 5 秒...");

    // 等待 5 秒
    std::thread::sleep(Duration::from_secs(5));

    // 停止流
    drop(stream);

    // 获取录制的数据
    let recorded_samples = recorded_data.lock().unwrap().clone();

    println!("录制完成，共收集 {} 个样本", recorded_samples.len());

    // 保存为 WAV 文件
    save_as_wav(&recorded_samples, sample_rate, channels)?;

    println!("录制保存为 recorded.wav");

    Ok(())
}

fn save_as_wav(samples: &[f32], sample_rate: u32, channels: u16) -> Result<()> {
    use hound::{WavSpec, WavWriter};

    // 创建 WAV 规格
    let spec = WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    // 创建 WAV 写入器
    let mut writer = WavWriter::create("recorded.wav", spec)?;

    // 将 f32 样本转换为 i16 并写入
    for &sample in samples {
        let i16_sample = (sample * i16::MAX as f32) as i16;
        writer.write_sample(i16_sample)?;
    }

    // 完成写入
    writer.finalize()?;

    Ok(())
}
