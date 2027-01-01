use crate::domain::MatchReport;

pub fn render_og_card_svg(report: &MatchReport) -> String {
    let pair = format!(
        "@{} × @{}",
        escape_html(&report.user_a.handle),
        escape_html(&report.user_b.handle)
    );
    let archetype = escape_html(&report.archetype);
    let tier = escape_html(&report.tier_label);
    let grade = escape_html(&report.grade);
    let click_note = escape_html(
        report
            .chemistry_highlights
            .first()
            .map(|s| s.as_str())
            .unwrap_or("Aligned conversational chemistry."),
    );
    let obsessions = if report.shared_obsessions.is_empty() {
        "Distinct worlds".to_string()
    } else {
        report
            .shared_obsessions
            .iter()
            .take(4)
            .map(|t| format!("#{}", escape_html(t)))
            .collect::<Vec<_>>()
            .join("  ")
    };
    let overlap = if report.peak_overlap_hours_utc.is_empty() {
        "Async schedules".to_string()
    } else {
        format!(
            "{} UTC",
            report
                .peak_overlap_hours_utc
                .iter()
                .map(|h| format!("{:02}:00", h))
                .collect::<Vec<_>>()
                .join(" · ")
        )
    };

    let mut bars = String::new();
    for (idx, p) in report.pillars.iter().enumerate() {
        let y = 328 + idx * 42;
        let w = if p.available {
            ((p.score / 100.0) * 320.0).max(10.0)
        } else {
            0.0
        };
        let label = escape_html(&p.name);
        let val = if p.available {
            format!("{:.1}", p.score)
        } else {
            "N/A".to_string()
        };
        bars.push_str(&format!(
            r##"<text x="80" y="{y}" fill="#1c1917" font-family="Inter, Liberation Sans, DejaVu Sans, sans-serif" font-size="17" font-weight="600">{label}</text>
               <rect x="330" y="{ry}" width="320" height="8" rx="4" fill="rgba(28,25,23,0.10)" />
               <rect x="330" y="{ry}" width="{w:.1}" height="8" rx="4" fill="#b85d43" />
               <text x="670" y="{y}" fill="#6b6560" font-family="DejaVu Sans Mono, Liberation Mono, monospace" font-size="17">{val}</text>"##,
            ry = y - 10
        ));
    }

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">
  <defs>
    <radialGradient id="warmWash" cx="15%" cy="15%" r="60%">
      <stop offset="0%" stop-color="#b85d43" stop-opacity="0.10" />
      <stop offset="100%" stop-color="#faf8f5" stop-opacity="0" />
    </radialGradient>
  </defs>
  <rect width="1200" height="630" fill="#faf8f5" />
  <rect width="1200" height="630" fill="url(#warmWash)" />
  <circle cx="96" cy="74" r="9" fill="#b85d43" />
  <text x="118" y="84" fill="#1c1917" font-family="Georgia, Liberation Serif, DejaVu Serif, serif" font-size="34">twinder</text>
  <text x="80" y="170" fill="#1c1917" font-family="Georgia, Liberation Serif, DejaVu Serif, serif" font-size="52">{pair}</text>
  <text x="80" y="218" fill="#b85d43" font-family="Georgia, Liberation Serif, DejaVu Serif, serif" font-size="28">{archetype}</text>
  <text x="80" y="248" fill="#6b6560" font-family="Inter, Liberation Sans, DejaVu Sans, sans-serif" font-size="18">{tier}</text>
  <text x="1120" y="176" text-anchor="end" fill="#1c1917" font-family="Georgia, Liberation Serif, DejaVu Serif, serif" font-size="96">{score:.1}</text>
  <text x="1120" y="220" text-anchor="end" fill="#3b6a58" font-family="DejaVu Sans Mono, Liberation Mono, monospace" font-size="28" font-weight="700">GRADE {grade}</text>
  <line x1="80" y1="278" x2="1120" y2="278" stroke="rgba(28,25,23,0.10)" stroke-width="1.5" />
  {bars}
  <rect x="750" y="308" width="370" height="90" rx="14" fill="#ffffff" stroke="rgba(28,25,23,0.09)" />
  <text x="774" y="338" fill="#9a938c" font-family="DejaVu Sans Mono, Liberation Mono, monospace" font-size="13">SHARED OBSESSIONS</text>
  <text x="774" y="372" fill="#1c1917" font-family="Inter, Liberation Sans, DejaVu Sans, sans-serif" font-size="19" font-weight="600">{obsessions}</text>
  <rect x="750" y="414" width="370" height="78" rx="14" fill="#ffffff" stroke="rgba(28,25,23,0.09)" />
  <text x="774" y="444" fill="#9a938c" font-family="DejaVu Sans Mono, Liberation Mono, monospace" font-size="13">PEAK OVERLAP WINDOW</text>
  <text x="774" y="474" fill="#1c1917" font-family="DejaVu Sans Mono, Liberation Mono, monospace" font-size="18">{overlap}</text>
  <rect x="750" y="508" width="370" height="74" rx="14" fill="#f3ede4" />
  <text x="774" y="534" fill="#9a938c" font-family="DejaVu Sans Mono, Liberation Mono, monospace" font-size="12">WHY YOU CLICK</text>
  <text x="774" y="562" fill="#1c1917" font-family="Inter, Liberation Sans, DejaVu Sans, sans-serif" font-size="14">{click_note}</text>
</svg>"##,
        score = report.overall_score
    )
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
