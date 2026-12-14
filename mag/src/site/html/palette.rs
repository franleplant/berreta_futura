use crate::cover::art::luminance;
use anyhow::Result;
use image::RgbImage;
use std::collections::BTreeMap;
use std::path::Path;

type Color = [u8; 3];

fn light(rgb: Color) -> f64 {
    luminance(rgb.map(|v| f64::from(v) / 255.0))
}

fn contrasting(edge: Color) -> (Color, Color) {
    let ink = if light(edge) <= 0.26 {
        [255, 248, 232]
    } else {
        [16, 17, 20]
    };
    let mut fill = edge;
    let target = light(ink) + 0.05;
    while (light(fill) + 0.05).max(target) < 4.5 * (light(fill) + 0.05).min(target) {
        fill = fill.map(|v| v.saturating_sub(1));
    }
    (fill, ink)
}

fn dominant(pixels: &[Color]) -> (Color, f64) {
    let bucket = |pixel: Color| pixel.map(|v| v / 16);
    let close = |a: Color, b: Color| (0..3).all(|i| a[i].abs_diff(b[i]) <= 1);
    let mut bins = BTreeMap::new();
    for &pixel in pixels {
        *bins.entry(bucket(pixel)).or_insert(0usize) += 1;
    }
    let mut ranked: Vec<_> = bins.into_iter().collect();
    ranked.sort_unstable_by_key(|&(rgb, count)| (std::cmp::Reverse(count), rgb));
    let &(center, _) = ranked
        .iter()
        .take(24)
        .max_by_key(|&&(rgb, n)| {
            let support: usize = ranked
                .iter()
                .filter(|(other, _)| close(rgb, *other))
                .map(|(_, count)| count)
                .sum();
            (support, n)
        })
        .expect("cover sampling grid has pixels");
    let mut group: Vec<_> = pixels
        .iter()
        .filter(|&&p| close(center, bucket(p)))
        .collect();
    let mid = (group.len() - 1) / 2;
    let rgb = [0, 1, 2].map(|i| group.select_nth_unstable_by_key(mid, |p| p[i]).1[i]);
    (rgb, group.len() as f64 / pixels.len() as f64)
}

fn sample(image: &RgbImage, phone: bool) -> (Color, bool) {
    let (w, h) = (f64::from(image.width()), f64::from(image.height()));
    let ratio = if phone { 1.0 / 0.86 } else { 1.23 };
    let width = w.min(h * ratio);
    let height = h.min(w / ratio);
    let left = (w - width) * 0.5;
    let top = (h - height) * if phone { 0.29 } else { 0.32 };
    let mut edge = Vec::new();
    let mut border = Vec::new();
    for i in 2..87 {
        for j in (2..87).step_by(2) {
            let x = f64::from(i) / 88.0;
            let y = f64::from(j) / 88.0;
            let color = image
                .get_pixel((left + width * x) as u32, (top + height * y) as u32)
                .0;
            let seam = if phone {
                (0.76..=0.94).contains(&y)
            } else {
                x <= 0.09
            };
            if seam {
                edge.push(color);
            }
            if !(0.1..=0.9).contains(&x) || y < 0.08 {
                border.push(color);
            }
        }
    }
    let (color, support) = dominant(&edge);
    (
        if support < 0.32 {
            dominant(&border).0
        } else {
            color
        },
        support < 0.55,
    )
}

fn variables(image: &RgbImage, phone: bool) -> String {
    let size = if phone { "phone" } else { "desktop" };
    let (edge, busy) = sample(image, phone);
    let (fill, ink) = contrasting(edge);
    let (button, label) = if light(fill) < 0.13 {
        ("#fff8e8", "#101114")
    } else {
        ("#101114", "#fff8e8")
    };
    format!("--{size}-edge:#{};--{size}-fill:#{};--{size}-ink:#{};--{size}-fade:{}%;--{size}-accent:{};--{size}-button:{button};--{size}-label:{label};",
        hex::encode(edge),hex::encode(fill),hex::encode(ink),if busy{28}else{17},if ink[0]==255{"#e3ff54"}else{"#101114"})
}

pub(super) fn style(art: &Path) -> Result<String> {
    let image = image::open(art)?.into_rgb8();
    Ok(variables(&image, false) + &variables(&image, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_crop_reads_its_own_edge() {
        let art = RgbImage::from_fn(160, 160, |_, y| {
            image::Rgb(if y < 110 { [190, 5, 5] } else { [10, 210, 20] })
        });
        assert_eq!(sample(&art, false).0, [190, 5, 5]);
        assert_eq!(sample(&art, true).0, [10, 210, 20]);
    }

    #[test]
    fn text_contrast_survives_midtones() {
        for edge in (0..=255)
            .map(|n| [n; 3])
            .chain([[246, 64, 45], [12, 190, 93]])
        {
            let (fill, ink) = contrasting(edge);
            let (a, b) = (light(fill) + 0.05, light(ink) + 0.05);
            assert!(a.max(b) / a.min(b) >= 4.5);
        }
    }
}
