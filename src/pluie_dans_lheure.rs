use crate::I3ProtocolBlock;

/// The rain block for the i3bar, fetched through the shared `meteofrance`
/// crate (HTTPS + `/tmp/pluie_dans_lheure` cache live there now).
pub async fn get_rain_i3bar_format(
    lat: f64,
    lon: f64,
    rain_color: String,
) -> Option<I3ProtocolBlock> {
    let status = meteofrance::get_rain_string(lat, lon).await.ok()?;

    Some(I3ProtocolBlock {
        name: "pluie_dans_lheure".to_string(),
        full_text: status,
        color: Some(rain_color),
        ..Default::default()
    })
}
