pub struct Texture {
    pub width: usize,
    pub height: usize,
    data: Vec<u32>,
}

impl Texture {
    pub fn from_file(path: &str) -> Self {
        let img = image::open(path)
            .unwrap_or_else(|e| panic!("no se pudo cargar la textura '{}': {}", path, e))
            .to_rgba8();

        let width = img.width() as usize;
        let height = img.height() as usize;

        let data = img
            .pixels()
            .map(|p| {
                let [r, g, b, _a] = p.0;
                ((r as u32) << 16) | ((g as u32) << 8) | b as u32
            })
            .collect();

        Texture { width, height, data }
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> u32 {
        let x = x.min(self.width - 1);
        let y = y.min(self.height - 1);
        self.data[y * self.width + x]
    }
}
