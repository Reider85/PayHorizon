use std::path::Path;

use plotters::prelude::*;

use crate::{hostile_count, hypergeom_sf, liveness_slots, threshold};

pub fn write_plot(
    path: &Path,
    nodes: u64,
    hostile_fraction: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    let hostile = hostile_count(nodes, hostile_fraction);
    let root = BitMapBackend::new(path, (1100, 720)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption(
            format!(
                "PH-S0-S06: атака на консенсус (N={}, f={:.0}%)",
                nodes,
                hostile_fraction * 100.0
            ),
            ("sans-serif", 24),
        )
        .margin(35)
        .x_label_area_size(55)
        .y_label_area_size(80)
        .build_cartesian_2d(16u32..64u32, -18.0f64..0.0f64)?;

    chart
        .configure_mesh()
        .x_desc("размер комитета n")
        .y_desc("log10 P атаки")
        .draw()?;

    chart
        .draw_series(LineSeries::new(
            (16..=64u32).map(|n| (n, hypergeom_sf(nodes, hostile, n, threshold(n)).log10())),
            &RED,
        ))?
        .label("safety: P(X >= t)")
        .legend(|(x, y)| PathElement::new([(x, y), (x + 24, y)], RED));

    chart
        .draw_series(LineSeries::new(
            (16..=64u32).map(|n| {
                (
                    n,
                    hypergeom_sf(nodes, hostile, n, liveness_slots(n)).log10(),
                )
            }),
            &BLUE,
        ))?
        .label("liveness: P(X >= n-t+1), 1 раунд")
        .legend(|(x, y)| PathElement::new([(x, y), (x + 24, y)], BLUE));

    chart
        .draw_series(LineSeries::new(
            (16..=64u32).map(|n| {
                let p = hypergeom_sf(nodes, hostile, n, liveness_slots(n));
                (n, p.powi(3).log10())
            }),
            &GREEN,
        ))?
        .label("liveness: 3 раунда (p^3)")
        .legend(|(x, y)| PathElement::new([(x, y), (x + 24, y)], GREEN));

    chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.85))
        .border_style(BLACK)
        .draw()?;

    root.present()?;
    Ok(())
}
