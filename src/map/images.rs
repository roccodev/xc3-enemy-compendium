struct ImageMetadata {
    // Map images are oriented X+ Z+ Y-
    top: (f32, f32, f32),
    bottom: (f32, f32, f32),
    scale_factor: f32,
}
