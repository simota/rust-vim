&[
Case { encoding: Encoding::Utf8, source: &[65, 128, 66], byte: 128, expected: &[65, 128, 66] },
Case { encoding: Encoding::Utf8, source: &[65, 128, 66], byte: 255, expected: &[65, 255, 66] },
Case { encoding: Encoding::EucJp, source: &[65, 255, 66], byte: 128, expected: &[65, 128, 66] },
Case { encoding: Encoding::EucJp, source: &[65, 255, 66], byte: 255, expected: &[65, 255, 66] },
Case { encoding: Encoding::Cp932, source: &[65, 129, 48, 66], byte: 128, expected: &[65, 128, 48, 66] },
Case { encoding: Encoding::Cp932, source: &[65, 129, 48, 66], byte: 255, expected: &[65, 255, 48, 66] },
Case { encoding: Encoding::Named("utf-16le".into()), source: &[65, 0, 66, 220, 67, 0], byte: 128, expected: &[194, 128, 67] },
Case { encoding: Encoding::Named("utf-16le".into()), source: &[65, 0, 66, 220, 67, 0], byte: 255, expected: &[195, 191, 67] },
]
