fn generate_m_sequence(initial_state: u16, length: usize) -> Vec<i8> {
    let mut state = initial_state;
    if state == 0 {
        state = 0x0001; 
    }

    let mut sequence: Vec<i8> = Vec::with_capacity(length);
    
    for _ in 0..length {
        // 出力（LSB）を記録（1/0 -> +1/-1）
        let output_bit = state & 0x0001; 
        sequence.push(if output_bit == 1 { 1 } else { -1 });

        // 帰還値 (B3とB4のXOR) を計算
        let tap_11 = (state >> 5) & 0x0001;
        let tap_13 = (state >> 3) & 0x0001;
        let tap_14 = (state >> 2) & 0x0001;
        let tap_16 = state & 0x0001;
        let feedback_bit = tap_11 ^ tap_13 ^ tap_14 ^ tap_16;

        // 右シフト
        state >>= 1;

        // 新しいMSBを設定
        if feedback_bit == 1 {
            state |= 0x8000;
        } else {
            state &= 0x7FFF;
        }
    }

    sequence
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
// --- 1. 定数の設定 ---
    const SAMPLE_RATE: u32 = 44100; // サンプリングレート
    const M_PERIOD: usize = 65535;     // M系列の周期 (2^16 - 1)
    const REPETITIONS: u32 = 1;  // 繰り返し回数
    
    // 合計サンプル数: 15周期 * 1000回 = 15000サンプル
    let total_samples: usize = (M_PERIOD as u32 * REPETITIONS) as usize;

    // --- 2. RMSスケーリング値の計算 ---
    // 目標RMS: -10 dBFS (Full Scaleに対するデシベル)
    // RMS電圧比 A = 10^(dBFS / 20)
    let target_dbfs: f32 = -10.0;
    let amplitude_scale: f32 = 10.0_f32.powf(target_dbfs / 20.0);
    
    println!("目標 RMS: {} dBFS", target_dbfs);
    println!("振幅スケーリング係数: {:.4}", amplitude_scale);

    // --- 3. M系列信号の生成 ---
    let initial_state = 0x1000;
    
    // 信号を生成
    let raw_m_sequence = generate_m_sequence(initial_state, total_samples);

    // --- 4. WAVファイルの設定 ---
    let spec = hound::WavSpec {
        channels: 1,                 // モノラル
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,         // 16ビット符号付き整数 (i16)
        sample_format: hound::SampleFormat::Int,
    };

    // ファイル名とライターの準備
    let filename = "m_sequence_rms_m10db.wav";
    let mut writer = hound::WavWriter::create(filename, spec)?;
    
    // 最大値 (i16の最大値)
    let max_val = i16::MAX as f32;

    // --- 5. サンプルのスケーリングと書き出し ---
    for &sample in raw_m_sequence.iter() {
        // i8 (±1) を f32 に変換
        let float_sample = sample as f32;
        
        // RMS係数でスケーリングし、i16の範囲にクリッピング
        let scaled_float = float_sample * amplitude_scale;
        
        // i16の符号付き整数に変換 (float * max_val)
        let final_sample = (scaled_float * max_val).round() as i16;
        
        writer.write_sample(final_sample)?;
    }

    writer.finalize()?;
    println!("\n✅ WAVファイル '{}' の書き出しが完了しました。", filename);
    println!("総再生時間: {:.2}秒", total_samples as f32 / SAMPLE_RATE as f32);

    Ok(())
}